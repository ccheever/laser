# Response to the contract-analyze audits

## Round 5

The independent audit of 03cc742837 confirmed F-1 through F-7 and
all eleven coverage rows. Its remaining finding was F-8. The reviewer
saw no differing result from unmodified K in the cases they tried.
The counts below use zero-based vector indices.

### F-8. Two edits passed all 1,699 answers

I reproduced both passing edits before adding any cases. The control
and both mutants passed the old stream. I added 62 answers from the
unmodified Rust library. In that 1,761-case stream, N18 failed at
1701 and N21 at 1737. Both edits are now permanent members of
[the seeded checks](oracle/reviewer.py).

* **N18, format.lsrk.** Treating a range end as inclusive quotes
  `¡` as an escape. The new locality cases include `¡`, `x®` and
  `Ͱ`, their neighbors and batches spanning both sides of all 1,824
  changes in the non-ASCII Rust Debug escape predicate. That includes
  912 printable end points. Independent suggestion cases use the
  same characters in a rejected string literal. The mutation fails
  both operations when their cases run separately. This exercises the
  binary search as well as the generated table.
* **N21, url.lsrk.** Comparing a longer permission against the raw
  URL prefix makes `https://a.com:4` allow `https://a.com:443/x`
  and `http://h:8` allow `http://h:80`. The normalized origins omit
  the default ports. Rust returns `analyze-undeclared-capability`.
  Both check_all and check now refuse N21 independently. The cases
  include equal, shorter and longer origins, an equal-length mismatch,
  a matching non-default port and explicit default ports.

### Further work on the partial rows

* **lib.rs.** A checked view with `let x = [1, 2]` and `press=go(x)`
  failed at 1699. Rust suggested `number[]` and K printed `<type>`.
  K now follows lexical aliases at every descent and saves pending
  list and option suffixes at the far end of the output buffer.
  Fourteen answers cover both APIs, nested constructors, addition
  and conditional initializers. General inference, including pattern
  scopes, still needs the type provider and a common input representation.
* **suggestions.rs.** A caller-built File with a source and a send
  named nativeCall failed at 1778. Rust kept the candidate while K
  called the command unknown. The wire now preserves Source, Send
  and Event. K examines every matching declaration. Seven answers
  cover kind, order, absence and an unrelated send. Rust still supplies
  expanded, scoped syntax and pattern bindings.
* **rereads.rs.** The dependency still lacks a K equivalent of
  `inline::calls::expand_file` on the authored tree. The syntax
  walk provider consumes separate row, cell, range and edge tables.
  The adapter continues to supply retained component bodies and
  lexical bindings. No additional completion credit is claimed.

### Verification safeguards

* The ordinary harness compares 24 operations. In addition to the
  operation skip checks, [the control driver](oracle/entries.py)
  discovers 22 adapter entries and builds a separate executable for
  each. The result of each K call must affect the comparison. Returning
  the corresponding unmodified Rust answer after calling K must fail
  that dependency check. Twenty property inputs are also harvested
  with the component-only span table used by the public adapter.
* Workspace growth reaches the last u32 word count. Output reserves
  three status values. Negation no longer consumes an input offset bit.
  Private K and Rust tests cover width and retry arithmetic. The
  aggregate document must still fit a single u32 slice. No segmented
  transport or multi-gigabyte allocation test is claimed.
* All four base files match snapshot 007. I also refreshed the unused
  type frame provider and copied its type row dependency. All 30
  vendored K files match their respective owners at the merge.
* The checker validates compiler report version 2, exit status, entry
  path, completion and named test outcomes. It rejects invalidation
  and entry errors. The list/set mutation must fail exactly
  test_list_not_literal_set. The stock suite has no failing tests.
  The analyzer uses no serde, target-dependent float min/max or
  profile-dependent wrapping arithmetic. The public API has no
  caller-owned mutable state to restore after a panic.
* See [research.md](research.md) for the mutation ledgers and
  [evidence.json](evidence.json) for the actual commands and counts.

### Final results on 3214567e

The clean full clone and standalone K archive at ee8c8a0280 both
passed. The 1,784-vector stream rejects N18 at 1715 and N21 at 1751
after the composite advice additions. Both targets approved 3,313
of 4,551 Lean sites. All 1,926 three-arm tests and 5,235 loan probes
passed. All 58 required mutations were refused. Both analyzer tests
passed and contract-lower passed 205 with three ignored. The adapter
matched all 1,784 answers, 20 additional component-only property
projections and one million inputs each for chords and URLs. All 223
analyzer functions ran. All 24 operation skips and 22 separate Rust
answer substitutions failed their dependency checks.

## Round 4

The independent review at 549c1a092f confirmed all eleven coverage
rows. It found no wrong answer in 40 cases and one million generated
origin and URL pairs. The three new findings concern checkout
reproducibility, a missing test and the cost of two set operations.
The original M5 reproduction used 335a4d45. The compiler pin advanced
before the changed K was built. The mutation sweep and both verification
runs used 3214567e. Merging e8e8008207 after 3dfd1fda9d brought in the
new compiler without changing this crate or its inputs.
Earlier sections describe earlier trees and counts.

### F-5. Base snapshot label stopped a clean checkout

The audited check required the newest directory name to equal the
copy's recorded origin, even when the files were identical. Commit
73e92a0072 replaces this rule in [snapshot.py](oracle/snapshot.py).
It checks the manifest and SHA-256 digests even in an archive. Where
the snapshots are present it selects the numerically latest directory,
compares each file byte for byte, prints the matching version and
records it. The copy's origin remains in vendor/base/SNAPSHOT.

I refreshed fields, number, text and radix from 007 along with the
syntax and type providers. The URL normalizer and Windows shortcut
code now use base_whitespace. The syntax provider uses base_nibble
and the current is_signed label directly. In a scratch test, copies
of the same four files under a later label passed. Replacing just
number.lsrk in that directory failed with the targeted refresh error.
The full check runs in a clean local clone with the complete snapshot
directory. The K-only archive has neither the published tree nor a
Rust source setting.

### F-6. Raw NUL in a displayed identifier escaped detection

I reproduced M5 with the earlier 1,603 vectors. All passed with raw
output in ca_shown. The [new cases](oracle/round4.rs) rename the
action and handler in a caller-built Checked and exercise both press
and navigate through check_all and check. They cover plain names,
NUL, a combining mark and NUL on either side of the suffix delimiter.
The correct K already agreed with Rust. M5 now fails at vector 1605,
operation 7. Vectors 1603 and 1604 give the plain-name control.
[reviewer.py](oracle/reviewer.py) keeps M5 as a required public
byte mismatch. The adapter comparison also checks reconstructed text.

### F-7. Quadratic frame and locality lookups

[frame.lsrk](frame.lsrk) walks each component's ordered owned keys
alongside the ordered reads. A missing key stops the merge as soon
as the owner passes it. The frame operation indexes the selected
action's ordered writes with a row handle and a mark per key. Each
allowed name marks its write by binary search. A final pass returns
the first unmarked write with its original chain, or the complete
ordered set. No caller-side sorting or filtering was added.

The frame bound is O(W + A log(W+1)) key operations for W writes
and A allowed names. Locality uses O(R + C + S) key operations for
R reads, C components and S total owned slots. Each successful read
advance consumes an owned slot, and a failed component stops at the
first missing read. Comparison cost also depends on name length.
The input already reserves at least 25 workspace words per row.
The index takes two per write and needs no further allocation.

Vectors 1623–1680 cover these paths, including repeated allowlist
entries, reversed keys, UTF-8 prefixes, empty and NUL names, gaps,
multiple matches and shared state. The equality mutation in ca_subset
now fails on equal-size sets at 1672. The scale check compares stock
and integrated results at 10,000, 20,000 and 40,000 slots. The
[trace](oracle/entries.py) measures key comparisons separately from
timing. Returning to either nested scan exceeds its bound.

The following measurements are from a single macOS arm64 debug
run with the public Rust API. K times include the adapter. The trace
counts come from a separate run. The stock and K verdicts agreed at
each size.

| Slots | Stock frame ms | K frame ms | Stock locality ms | K locality ms | Frame comparisons | Locality comparisons |
|---:|---:|---:|---:|---:|---:|---:|
| 10,000 | 5.755 | 16.631 | 0.641 | 12.342 | 237,262 | 10,000 |
| 20,000 | 11.603 | 31.339 | 1.380 | 25.740 | 514,496 | 20,000 |
| 40,000 | 25.319 | 64.214 | 2.772 | 52.659 | 1,108,962 | 40,000 |

### Verification

The full clone and standalone K checks passed on compiler 3214567e.
Both targets certified 3,288 of 4,543 sites. The current bounds
reflect 47 additional certified sites and 26 additional residual
checks after the changes to K and its dependencies. The checks
refused 52 public mutations and one internal mutation. The integration
entered all 221 analyzer functions and refused all 24 bypasses.
See [evidence.json](evidence.json) for the commands and counts.

### Additional work on lib.rs

For pick(pair).b, the previous K suggested a generic parameter type
where stock Rust said string. I captured the discrepancy before
changing K. Vectors 1681–1698 exercise function-result fields, a
conditional receiver, local aliases, chained aliases and literal
values. [members.lsrk](members.lsrk) follows lexical binding markers
and declared return types. The identifier and initializer stay in
different scopes. The row remains partial for general inference,
type display inputs and public reexports. The other partial rows
still need the expanded syntax and scope inputs in [coverage.csv](coverage.csv).

See the [round 4 mutation ledger](oracle/round4-sweep.tsv),
[equivalent changes](mutation-survivors.tsv) and
[reproduction notes](research.md) for the five edited K files.
All 200 sampled edits have an outcome. Timeouts are recorded
separately from observed wrong answers.

## Follow-up on the checked wrapper

The results below describe the earlier commits. The new checked
wrapper export and regression cases are documented in [research.md](research.md).
Declared fields, including nested paths rooted at component bindings,
now have type lookup in K. Computed receivers and local scopes still
need general inference. The current [evidence](evidence.json) tracks
the compiler and comparison counts for the updated tree.

## Rounds 2 and 3

The two reports cover the same analyzer tree at aa1a78cb and 513a16a27.
They supersede the first response below. I reconstructed the cases from
both reports. The Linux reviewer drivers were unavailable on this host.
These are lane results on macOS arm64, pending independent review.

I merged 513a16a27, copied the three base files from snapshot 006 and
removed the obsolete number-only pin in 8c5e21d45. The check compares
each file with the published snapshot and prints its version. Standalone
archives carry the three published SHA-256 digests. The vectors, Unicode
data check and build evidence use compiler 91ed8193.

Commit 39cbdf41e records the stock results before the K changes in
def37000f. The old K passed the first 1,534 vectors and differed on
21 of the 33 additions. Counts below use zero-based vector indices.
The original failure set was 1534–1542, 1545–1547 and 1549–1557.

### F-1 and R2-1. Embedded NUL

The first repair covered chord slices only. K now quotes zero as 0xfe
in every framed name, displayed identifier and normalized origin,
including URL refusal text. The adapter restores the zero before
constructing the public string. Raw Display output is length-delimited.
In a chain or optional slot, a one-byte 0xfd field preserves an empty
string separately from a terminator or absent slot. Neither reserved
byte occurs in valid UTF-8. Binary span indices and counters stay raw.

- 1534–1536 exercise forwarded and conditional shortcuts, their notes
  and the world key with embedded zeros in both surface and action.
- 1537–1544 compare both check_all and check on the bad declaration,
  bad source URL, normalized NUL host, and permitted normalized host.
- 1551–1557 cover missing After names, unresolved Clock text, offending
  slots, multi-link chains and allowed writes, including empty strings.
  1558 compares Display with NUL in both message and note.
- The full check uses both URL APIs on a seeded million source words.
  It compares complete typed diagnostics including their spans and
  notes, and checks the first-error result for every input. The run
  included 350,526 NUL inputs and 102,015 permitted URLs overall.
  The independent million-chord stream remains in the check.

### F-2 and R2-2. Locality Debug escaping

K now calls ca_quote for each read slot or component in a Debug
collection. Single matches retain the original name. Vectors 1545–1550
cover zero, one and multiple matches with NUL, quotes, backslash,
newline, combining marks, controls and non-ASCII text. The full check
compares the Unicode table with all scalar values on the pinned Rust.

### F-3 and R2-3. Four undetected changes

The previous owner case allowed x while writing n. That could not
distinguish the arm filter. Vectors 1559–1562 cross Root and Arm owners
with an empty allowlist and an allowlist containing n. The clock pair
1563–1564 changes only the resource name. The capability tests use
distinct command spans so deduplication cannot hide a missing command.
The four independent mutations are permanent in oracle/reviewer.py.
The check requires a matching control and a byte mismatch for each edit.

| Edit in both audits | First mismatch | Operation |
|---|---:|---:|
| n07 / r07 remove wakelock | 1565 | 7 |
| n08 / r08 remove openDevTools | 1566 | 7 |
| n10 / r10 ignore Arm ownership | 1561 | 22 |
| n12 / r12 lose the exactTime clock flag | 1563 | 17 |

### F-4 and R2-4. Span table cost

Doc::open now interns Span with a HashMap using the syntax type's own
Hash and Eq. The vector still supplies first-seen IDs and the original
coordinates for lookup. The adapter does one expected constant-time
lookup per row. It never iterates the map to assign IDs. The full
check compares stock and integrated calls to check_all, check, warnings,
check_windows_shortcuts and resource_clock_warnings on 5,000 buttons
and 15,000 text nodes. The two cases carried 10,002 and 30,002 distinct
spans. Timings go to stock-spans.log and spans.log in the run directory.
The final five-call debug measurements on macOS were 104.7 ms through
the adapter versus 10.1 ms stock for buttons, and 299.7 ms versus 8.1 ms
for text. This still leaves substantial integration overhead. Different
machines make the Linux audit timings unsuitable as a paired baseline.

### Broader recheck

The [36 file sweeps](oracle/sweep.tsv) cover 1,439 sampled changes.
[Replaying the 22 survivors](oracle/recheck.tsv) against the extended
suite caught missing mutation and timer targets, a spurious call frame,
an empty witness link, a duplicated modifier, an invalid F-key digit and
two absent-row reads. The remaining 14 have individual explanations in
[mutation-survivors.tsv](mutation-survivors.tsv). The earlier ledgers
are retained for the first review. See [research.md](research.md) for
the batching method and [timeout replays](oracle/timeouts.tsv).

The extended suite contains 1,586 vectors and 130 private tests. Both
native64 and Wasm32 certified 3,232 of 4,461 sites, with 1,229 residual.
The check enforces those bounds. The three partial Rust rows and the
document and workspace width limits remain as described in README.md.
In particular, the lib.rs advice for inferred record fields can still
show the generic type placeholder. No large-address-space parity or
new independent verdict is claimed.

## Round 1 history

The audit of 95645d51d refuted the original completeness claim. I removed
the source-expression tests, fixed the observed differences and reduced
three coverage rows to partial. The later reviewers reproduced additional defects in that revision.

### Reproduction

The report names a Linux scratch driver and case directories outside this
lane. The files themselves were unavailable here. I reconstructed inputs
from the snippets and case descriptions in the report, including typed and
hand-built Checked values. These are regressions for the reported 30
differences, without a claim of byte identity to the original corpus.

Commit 5ad08b18b added the regressions before the fixes in 33ffc968a.
The initial Wasm run differed from stock Rust on 109 of 705 comparisons.
The count includes paired check and check_all operations and extra control
variants. I also reproduced the NUL crash in the old adapter. Later, the
mutation review exposed another discrepancy. Commit 922591bca reproduced
four missing module-event hints before 6d7300661 fixed the element-name
offset. The table below uses zero-based vector numbers.

### Findings and checks

| Finding | Change | Evidence |
|---|---|---|
| F1, input kind | K uses ASCII case folding for control classification and reuses it in payload selection. | audit::cases pairs Selection and InputEvent, direct and through action props, across nine type strings. It checks both acceptance directions and payload text. |
| F2, nested calls | K retains the outermost enclosing call when reporting then-self-send. | Direct, one-hop and longer chains in audit::cases, plus m12. |
| F3, inferred argument types | K handles loop items and indices, list and option constructors, length, templates, conditional arms and function returns. | Typed and constructed examples in audit::cases, test_loop_bindings, test_resource_advice and test_invoke_in_loop. General inference remains a lib.rs limitation. |
| F4, quoted dots | K extracts the final segment from the rendered argument, preserving the closing quote. | Single and repeated dots in audit::cases and the hand-built Checked cases. |
| F5, debug text | The committed escape ranges come from the pinned Rust toolchain. K formats scalars and checks alphabetic initials with the base snapshot. | The full check regenerates and compares all 1,112,064 Unicode scalars. audit::cases and suggestions::propagation exercise diagnostic bytes, including combining marks, invisible characters and controls. |
| F6, textarea | K treats markup other than none as an editor. | Absent, none and markdown select diagnostics in audit::cases and audit::handlers. |
| F7, NUL | The first patch quoted zero in direct chord text only. See F-1 above for the remaining paths. The Rust transport restores it before constructing a String. | Five Windows shortcut cases in audit::cases, including repeated NUL. The old adapter panicked with length 8 and index 1646273122. |
| F8, surviving faults | The full check now includes all twelve reviewer edits and a passing control. | The fault table below gives the individual refusals. |
| F9, circular tests | Removed all 327 extracted guard tests and the generator. New differential cases run public operations and private reference passes. The K-only fixtures call the actual routines for workspace, state and order. The wire constant table also checks the caller's tag numbering. | 1,534 comparisons and 125 private tests. The two ledgers below replace the previous follow-up claims. |
| F10a, owners | The adapter sends one owner tag per entry. K selects the corresponding owner by state index and omits missing or arm-owned entries. | The original suggestions::cases allowlist missed this guard. See F-3 above for the replacement cases. |
| F10b–f, projection | Incomplete type text now rejects a question-mark component. General inference and public type reexports remain partial. Rust still supplies type displays, lexical bindings, retained expansion, module markers and decimal spelling. | coverage.csv and research.md identify the boundary. The full comparison, entry trace and per-operation bypass tests measure what runs in K. |
| F11, evidence | Added Lean regression bounds, explicit calls to all 24 operations and generated chords. | The first target was 3,219 approved and at most 1,230 residual sites. That run recorded 3,221 approved and 1,228 residual. Standalone counts include 32 surfaces, 20 properties, 12 clock, 17 slot reads, 225 chord, 24 declaration, 29 Windows and 43 world checks. |
| F12, compiler | No silent defect was reported. Preserved the targeted compiler checks and verified on the updated pin. | Full native and Wasm builds, Pilot, sanitizers and all comparisons. |
| F13, limits | Kept the explicit ABI width and retry limits visible. They remain restrictions on the experiment. | Width, malformed tree and exhaustion tests, 4,485 loan probes and one-byte validation over all 256 byte values. No multi-gigabyte execution claim. |

### Reviewer mutations

The 32 original changes and 11 round 1 edits must produce a byte
mismatch. For m09, crossing the list sentinel can consume workspace
without changing public output. The check compiles the edited routine
and requires a failure of the named three-arm test.

| Audit edit | Required refusal observed |
|---|---|
| m01, duration | vector 776 |
| m02, fullscreenchange | vector 778 |
| m03, stop | vector 826 |
| m04, PageUp | vector 1281 |
| m05, negative exponent | vector 917 |
| m06, local clock | vector 897 |
| m07, depth 128 | vector 910 |
| m08, 4,096 steps | vector 913 |
| m09, list sentinel | test_list_not_literal_set |
| m10, numeric parameters | vector 880 |
| m11, conditional shortcut | vector 205 |
| m12, line number | vector 595 |

### Mutation records

- [Historical follow-ups](oracle/mutation-followup.tsv) covers exactly
  the 421 former expression-only rows. I replayed the edits on 407
  surviving lines or expressions. Fourteen were replaced by new logic,
  with the corresponding regression family recorded. Repeated operator
  positions are listed separately within the row.
- [Per-file replay](oracle/mutation-replay.tsv) records each of the 342
  accepted edits from the round 1 sweeps. Follow-up checks
  include 110 public or private pass vectors, 17 capacity checks and
  202 private K tests. Thirteen have equivalence arguments.
- [Remaining equivalent edits](mutation-survivors.tsv) gives a reason
  for each of the 18 distinct edits across those sets, plus one from the new sweep. These arguments
  concern documents in the caller's wire contract. They are reviewable
  reasoning, not machine proofs. The counts for the two sets overlap.

The per-file command, batching method, timeouts and scope of the
integration evidence are described in [research.md](research.md).
