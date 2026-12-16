# Forma edits

## Literal escaping

Rust's Contract literal test provides five strings. The oracle extracts the
unchanged function and those inputs from the binary module. Five further
vectors cover boundary scalars, empty input and non-ASCII text. Every vector
checks exact fit and one byte short. K borrows base snapshot 006's UTF-8
decoder, emits control escapes and quotes and returns a publication length.
There is no heap allocation within the writer. The caller owns backing.
A tab-to-newline mutation must produce a failing replay.

## Operations

The input boundary is the Rust function's decoded Value. A generic transport
retains type, order, byte length and payload. K validates its shape and UTF-8,
chooses all eleven op variants, selects file defaults, builds nested conditions
and reports the first invalid field in evaluation order. The reader lifts tags
and strings into Rust enum storage. The capture wrapper calls the original
function on the original Value first. It serializes that result independently
of the adapter. The first run observed 340 calls including additional probes
and 64 distinct input and result pairs. The new capture observed 339 calls with the same 64 distinct records. A tag swap failed the three-arm replay.

The assigned integration binaries include direct lowering and compile calls.
Running all 82 against the adapted CLI does not mean every case used a port.
An external dependent imports only the library. Keep partial claims separate
from package-wide replacement.

The literal microbenchmark allocates and drops both results on each call.
See oracle/baseline.txt. The K caller reserved six bytes per input byte plus
quotes. The Rust string grew as needed. Clock noise, the reserve policy and
the small distribution prevent a replacement conclusion.

## Rows, lines and parameters

The edit and history scanners can share quote and comment handling but differ
on an unmatched close. The inverse records the count as well as the byte
range of inserted lines. An empty range can stand for either no lines or
one empty line. The Rust sweep checks all three cases of prefix, suffix
and empty overlap and includes invalid spans. Rust owns syntax parsing and
lends component and parameter names and line numbers to the parameter editor.
The first expanded replay passed 160 cases across three builds, with 31
parameter probes, 54 scan, undo and span probes, and the 75 prior cases.

## Splitting and history

The split replay exercises missing and null fields separately, checks positive
u32 locations, strips one state colon, and retains the position of design ops.
The history join compares first values, scans the first occurrence of each
block and checks border order among common keys. Numeric zero signs compare
equal. Rust still projects the literals, scans styles and renders JSON. A
separate wasm32 build ran all 198 replay cases through Node. Eleven seeded
mutants were rejected.

## Final differential coverage

The committed replay contains 349 Rust vectors. The ten literal vectors
check every shorter capacity. There are 64 distinct design operation
records from 339 calls including probes, 62 line, history and span
records, 35 parameter records, 28 split records, 15 history comparisons,
14 row and placement cases, 38 state edits, 33 request cases, 26 file
selections and 24 comment checks. Thirty additional tests cover misuse and
internal boundaries, including the encoding refusal. All 379 cases passed on optimized native,
ASan/UBSan, Pilot and freestanding wasm32 in Node. Lean approved 1,167 of
1,800 production sites and 4,629 of 5,395 sites in the standalone Wasm
test build. Residual checks remain active.

The native line sweep uses seed 0x7949d05e for a million pairs and span
queries. It compares inverse payloads, restored bytes, one-hunk unified
diffs, quote and comment handling, word validation, overlap and selected
value ranges. The design-op sweep uses seed 0x684cdcf7 for another
million lists with missing or mistyped fields, nested conditions, and
multiple operations. It produced 319,498 successes and 680,502 errors.
The original Rust bodies and Cargo's actual exact-forma and serde_json
artifacts supply the expected tags, text, list order and first errors.
These generated comparisons run natively. The smaller committed sample
is what the other builds replay.

## Mutation findings

The earlier audit used 27 directed mutations and 12 seed-6
samples per implementation file. The checks used a fresh join inside each kmutate copy,
then run the WebAssembly replay under Node. The first pass over the 17
pre-planner files found 40 survivors in 204 samples. New guards exercise
partial writes, invalid tags and columns, hash collisions, empty paths,
same-line placement order, competing headers and parameter attributes.
The typed planner has its own sample and directed phase-order mutation.
The exact reasons for equivalent changes are in mutation-survivors.tsv.
The samples bound the evidence. They cannot establish exhaustive coverage.

The audit identified five missing vectors. The independent state probe
borrows test coordinates, so inline source forms do not establish a
parser claim. The Rust preformat body supplies their answers. Compound
border names now occur in the million-case sweep. The fixed comparison
also proved a real difference on a synthetic key past the line end. K
now applies the same clamp as the original Rust value_range.

Several first attempts survived. The high-value misses were a stale
digest of the right length, signed zero compared with a nonzero number,
a non-border row moved through the middle of a border group, removal of
a row sharing its line and forgetting a header across a comment. These
now have probes. Invalid UTF-8, malformed loans, partial decimal writes
and short payloads have separate checks. A pair of integer boundaries
was moved to private checked helpers so a test can distinguish the last
legal length from the first unrepresentable one without allocating 4 GiB.

## Dependencies and friction

The syntax state vocabulary comes from contract/syntax/tree/state.lsrk.
Only the required helpers are joined from the unchanged copies. Base 006
supplies UTF-8, whitespace and SHA-256. Serialized Value traversal, field
ordering, path sorting, last-value replacement, line navigation, escaping
and decimal emission are local K code. cli_fe_unknown implements Forma's
bounded_words rule for the two pieces of the unknown-operation message.
It truncates at a scalar boundary before allocating a full diagnostic.
The generic Forma folding implementation expects a contiguous input and a
larger joined provider set. No complete parser, formatter or folded app
is reproduced here.

The macOS 27 TAPI stubs failed with ld64.lld on this machine. The harness
selects the installed 26 SDK for Laser tests unless SDKROOT is supplied.
One parameter editor failed Lean's cutpoint check with a counted loop and
nested padding loops. A while loop and a checked space writer passed.
An attempted mutable local slice failed LSR1013. A helper now receives
the immutable declaration kind. These changes preserved the checks.

## Timing and memory

In oracle/baseline.txt each of the nine pairs covers 80,000 literal calls.
Median elapsed time was 10,661,417 ns for Rust and 6,185,334 ns for K.
The largest Rust result capacity was 32 bytes. The K caller reserved
80 bytes for the largest input. The paired process reached 2,457,600
bytes of resident memory on a separate run. This measurement cannot
attribute resident pages to one implementation. The reserve policy is a
space regression on this workload. These shared-machine timings do not
estimate server throughput.

## Limits on integration evidence

The assigned tests remain partial. Some cases drive the binary and
others call compiler or lowering entry points directly. Only observed
operation requests are harvested automatically. Other interfaces have
purpose-built probes. The adapter calls K at run time, but still relies
on Rust for syntax, app-level effects, diagnostics and aggregate output.
The K functions accept private argument projections, without a shared
store root. Only the retained snapshot has a metadata completion log. The dependent exact-agent-mcp only
links the contract library. Its passing tests cannot demonstrate coverage
of the binary-private functions. See REPORT.md and evidence.json for the
stock and adapted package failures.

## Compiler and dependency update

On 335a4d45, the 18 production sources built without the Rust tree.
The group has no f32 arithmetic, signed 64-bit slice, duplicate name or
missing call. The earlier audit's CLI unchecked invariants were outside
this group's implementation. Eight dynamic eq_at sites now share an
explicit length check and byte loop. Its guard exercises unequal UTF-8,
embedded NUL, short windows and the maximum offset. Literal needles stay
on eq_at. Production fixed arrays are small. Test-only buffers use a
one MiB Wasm stack. Both Wasm replays ran in Node. The provider uses
internal helpers from base 006 and the same byte-for-byte copies as
Forma. No compiler source changed in this lane.

The design dependency landed during the follow-up. oracle/design.py
selects the transitive definitions of forma_parse, forma_lines,
forma_history_edits and forma_history_order in scratch. The typed
adapter lifts public fields and passes the version tape to K. The
provider native build approved 673 sites with 762 residual guards.
The standalone check additionally runs 32 syntax and 32 history
records from the upstream Rust oracle, the first 16 distinct short
records per status or direction. Syntax records come from
forma/oracle/syntax.txt and history records from
forma/transactions/oracle/transactions.txt. The latter compare the
ordered revert result as well as forward edits.

Native seed 0x2ca9351d matched Rust on 266,246 accepted designs and
733,754 refusals. It compared 11,694 version pairs and the same number
of reversions. Seed 0x1ee7bc31 exercised a million requests per path.
The accepted counts were 218,136 parameter lines, 638,402 splits,
357,149 history pair lists, 189,926 digest maps, 428,239 optional
fields and 171,057 required fields. The sweep also checked files_json,
invalid nodes and truncation. Rust still owns JSON decoding and number
display. No serde-derived Rust decision counts toward a K claim.

The runtime control builds the probes with stock functions, then
compares the linked answers and confirms which K symbols returned.
It retries once per symbol with the binding skipped. Each skip must
change a result or fail the Rust test. The initial depth probe used
braces and did not distinguish zero. Nested parentheses fixed the
probe. The control covers 32 group bindings plus the four design
bindings when the design provider is linked. The integration trace
adds a receipt only after successful status conversion and runs each
assigned case separately. An observed call establishes execution of
that entry point only. It cannot establish complete K replacement.


## Typed planning and limits

The new plan.lsrk stores its ordered file, edit and restore descriptors
in an arena of CliFePlanRow. The borrowed path bytes live only through
the call. Keeping the missing-path refusal at the end preserves the first
failure when an earlier edit fails. The adapter applies that stream to
typed Rust payloads. It still owns the parsed tree and commits the
approved changed texts. The tested private ABI has u32 lengths and
cannot represent an arbitrarily large Rust string. Propagating checked
writer errors removes the negative-to-usize panic in fallible paths.
It cannot remove a host allocation limit or create a Rust error channel
for an infallible API.

## Shared records and compiler update 7

On 3214567e the standalone check used 25 production files in
sources.txt and 16 compiled modules. Lean approved 1,620 of 2,515
production sites. The remaining 895 guards execute at runtime. The
group's 393 tests and the design provider's 64 tests each ran in all
four configurations. Each laser test invocation names one nonempty
source. The harness checks the total returned by the native run and
the generated Wasm driver count independently.

The lead modules in oracle/shared.txt are imported as sibling files.
The staging directory holds hard links to those modules. It never
writes to them. Each group writer still owns its own implementation.
The base text and digest providers now come from snapshot 007, as do
the cursor and fields modules needed by lower. The unmodified copies in
vendor/lower supply the declaration resolver, fold selector and shown
index. oracle/vendor.py selects the required definitions for a separate
dependency module, excluding their stand-alone ABI annotations.

A frozen edit borrows interned fields and one ordered pair table.
cli_contract_store admits the six layouts. cli_contract_declared and
cli_contract_field determine the target, payload and order of work.
The bridge keeps the returned field projection and pins its strings
through the last edit or refusal. Each splice retains a typed selection
arena until every stale and duplicate test finishes. Parameter insertion
lends the offsets of the name, component, kind, default and attributes to
the editor. An independent ABI call cannot borrow an arena that a previous
call has dropped. Retaining the field projection is still necessary.

The loader returns paths in encounter order. Graph storage joins those
paths to their origins and pins package, owner, consulted and failure
ranges while K tests eligibility. The app directory and candidate
paths are OS byte strings. K tests directory boundaries, extension,
hidden app output, installed package components, UTF-8 of the relative
name and sort order. Rust reads directories, follows links and supplies
manifest names. Owner and consulted records remain metadata. A loaded
path is not proof that the path is writable.

A diagnostic has one row for its pass, ID, message, span, file and related
list. Contract planning consumes the primary location. The adapter lends
the resolved path from the compiler for each primary span, including
the empty path on a standalone diagnostic. K resolves that local loan,
retains batch order and checks the component and parameter delimiters in
one message. The full compiler source table and related locations remain
outside this projection. A direct compile, retained check or supplied
source snapshot uses the same session scope as an overlay compile.
Cache identity is local to the host loan. File clearing, type checking
and lowering still require the provider's Rust payloads.

The application parameter table selects four load results and preserves
the known roots on a failed package load. The borrowed token list owns
the indexed spellings until the app load is dropped. Rust pins the
backing arrays through OnceLock. The K lowerer builds the index, matches
the longest spelling, resolves declaration names and reports ambiguous
or missing names. The fold selector accepts only a matching, unpackaged
design. The actual fold, range checks and package icon data are pending.

The Rust library forbids unsafe code. A local dependency in the staged
workspace contains the generated bindings. Only the disposable manifest
and lockfile receive this path dependency and the stock stage restores
both before each comparison. The program and its tests still build
offline and locked. The runtime check verifies a skipped call for every
binding and a post-call return replacement for the new shared bindings.
Both controls must fail a test or change a stock answer.

The Wasm backend rejects custom linker flags when an arena crosses
modules. Removing the stack-size override allowed the unmodified replay
to pass. The graph's first monolithic loop failed the Lean cutpoint
check. Splitting ingestion and selection at the published graph ranges
kept the same predicates and certified the build.

## Shared selections, parameters and history

A coordinate can appear twice in an invalid batch. Admission first
checks every digest, so a stale third selection takes precedence over
two identical coordinates. K hashes the file once and interns the
matching digest as zero. The shared permutation returns original
operation positions. The typed syntax loan keeps its original order.

The original attribute table is ordered by syntax, while a JSON object
arrives in map order. Invalid keys are diagnosed before any attribute
value is examined. K inserts each key ordinal and the corresponding
packet position, then serializes the sorted range. The result stays
encoded until the edit or a Debug request. For removal the parsed
declaration lends only a name and line. The lookup therefore uses
absent IDs for fields outside that projection.

History needs two identities. Numeric zero and negative zero compare
equal, while the first source occurrence determines which spelling
is returned. Literal IDs implement equality. Lookup by key supplies
the source index. A later multiline occurrence can prevent a revert
even if the first literal is single-line. A separate spread lookup
preserves that case. The code outside the editable rows is interned
per pair, and common-border order uses two order handles per block.
Read and edit arenas live for the K call. Only the encoded result and
source projections survive for serialization and revert.

The initial linked history probe was built before the continuation
binding was added. Its binding inventory check correctly failed. A
fresh build exercised that binding and matched all 63 answers at that
stage. The full run also includes parameter and split probes. The
first parameter implementation failed Lean cutpoint checking inside
cli_fe_param_line. Separating the attribute insertion loop into
cli_fe_param_attrs preserved the checks and passed certification.

The first parameter sample missed two internal Boolean returns. The
caller also checks the writer status, so an end-to-end error vector
alone could miss the wrong return. Focused tests now check both the
Boolean and writer status, as well as a missing view and deletion
without a final newline. History had a similar gap at a failed push.
The audit keeps the original helper and its vectors, then instantiates
the same trial's helper under a different name with a one-byte budget
for the right-hand order. That budget cannot hold one u32. Success,
a published edit or a partial write in that copy fails the audit.
The production allocator and its limits are unchanged.

The first 72-sample run after importing the four records also exposed
an admission test which supplied a zero line but never varied the
row, value and digest IDs separately. The freeze test now removes
each required ID in isolation. A second mutation bypassed the check
that the inserted index matched the lookup. The arena contains one
entry and the lookup uses that entry's exact coordinates. Both
indices are therefore zero. This equivalence would need review if
the call ever accepted a batch.

The updated standalone replay passed 401 group cases and 64 design
cases on all four targets. Lean approved 1,655 group sites with 948
residual guards. The operation, wire, line and design sweeps each
processed a million inputs. Both adapters agreed on all 68 answers.
All 82 assigned cases passed. The trace reached K in 81 but none of
the assigned fixtures called the new history or selected-row bindings.
Those bindings have direct differential evidence only. The three
broader runs had identical named outcomes and six failed targets.
The notes app instruction count rose from 34,301,479 in stock to
35,438,706 with the group and 35,165,555 with the design provider.
Both increases matter even though stock already exceeds its budget.
The retry detected all seven non-equivalent survivors. The final
ledger has 296 refused changes and four equivalent ones at seed 6.

## Independent audit of revision 31a620780c

The missing-restore case needs a snapshot without a preceding missing
operation. A missing operation ends scheduling, so the old test could
never observe whether restores entered the missing-path scan. Both new
cases inspect every published step. A second missing operation makes the
dropped exit visible in the wire result even though the host stops
reading at the first refusal.

The add and remove comparisons borrow declarations independently of
syntax acceptance. The harness extracts the pinned Rust implementation
from split through remove, replacing just its two parser calls with a
supplied file. This lets the same add and remove bodies check colon
headers, nonbreaking space, comments, empty sections and adjacent
components. With seed 473a923e each operation ran a million times.
501,937 adds and 522,608 removals succeeded. The remaining cases matched
the complete Rust error strings. This comparison covers the editor after
projection. It makes no claim about which documents the parser accepts.

The style bridge projects expressions in the lowerer's preorder. The
K table now expands each actual and candidate style. Lookup borrows
one admitted site and its attribute ordinal in the same generation.
The retained resolver points at the immutable declaration bytes for a
single loan. The fold request passes the package sentinel and asks for
the source choice. Rust still evaluates the selected values and ranges.

The 64 KiB path threshold exercises a UTF-8 split inside a multibyte
scalar, an unequal tail and an exact restore. K compares raw fragments
and the final suffix. Rust retains the original path for the public
result. The probe compares the digest of the complete long diff and
a separate diff containing NULs. No 4 GiB fixture was allocated.
Packet, syntax and history projections still use u32 lengths. Their
whole-table limits and Rust allocation failures remain unverified.

Nine alternating pairs of 80,000 literal conversions on compiler
3214567e gave medians of 10.835 ms for Rust and 6.555 ms for K.
Peak result backing was 32 and 80 bytes respectively. The fresh
paired process reported 2,473,984 bytes maximum RSS. This machine
was shared during measurement. These timings cover literals only.


## Moving lookup tables out of the adapters

The largest file, forma_rows_check.rs, exercises the session through
38 cases. The remaining case calls rows::check on a folded design and
102 rows. Its K request is reproducible with repro/rows.lsrk. Submitting
a judgement for each row would assume the result that this test checks.

The old overlay projection assigned IDs in a Rust BTreeMap. The new
lookup.lsrk borrows the packed byte ranges, opaque values, a result
slice and storage for the base table. K clears and populates the table
and compares the complete bytes on a hash hit. An insertion prefix is
followed by a query suffix. A query miss leaves the table unchanged.
The first occurrence policy serves declaration, token, graph and
history keys. Last occurrence applies to the successfully parsed
snapshots. Token spellings include the chosen file ordinal and a tag
for resolved or written names, so a spelling cannot collide with a
token or a name in a different file.

The Unix path mode compacts each range independently. The single
counted loop keeps a leading slash and a leading relative dot,
ignores redundant separators and interior dot components, preserves
parent components and accepts non-UTF8 bytes. The input to compaction
is scratch. The keys returned to the compiler still use the original
PathBuf spellings. The compiler's public interface requires a borrowed
BTreeMap of text values and shares the Arc backing with the loader.

In a 20,000-case development comparison, Rust BTreeMap queries yielded
4,728 raw hits and 8,668 path hits. The native and Wasm probes check
the insertion boundary, empty entries, repeated misses, stale slots,
non-UTF8 components, unequal keys and overlapping ranges. A weakened
precondition on the private normalizer survived. Its only caller
checks both range inequalities before making the loan.

The first full run after linking failed while compiling stock boundary
vectors. The comment projection had gained a dependency on the K
binding. The stock capture now retains the original Rust lookup.
The adapter installer substitutes the K lookup only in the linked
tree. The prior version of the stock projection and the repaired one
compare byte for byte.

The comparison gate treats an identical stock failure as agreement
only after comparing the named test multiset, failed targets and exit
code. Missing names, changed outcomes, runner errors and different
targets fail the comparison. A reproduced failure is still a failure
for the port's integration rung.
