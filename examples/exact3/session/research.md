# Session port study

## Scope and ownership

The checks group contains the two input readers used by the test
driver and the fault-table tests. The other writers can start with
the fixed descriptors in types.lsrk and the boundaries in PLAN.md.
The portable declarations can now travel between K modules without
duplicating their definitions. The compiled checks API only needs
slices and scalars. A private parser cursor and its error writer share
one scratch module, with the files in [source order](checks/sources.order).
Contract syntax has private helpers, so the build appends the local
debug projections to one copy of that provider in scratch.

The original request checker treats decimal spelling, decoded
duplicate keys and failure order as observable. The K reader owns a
tape with parent, child and sibling links. It recognizes the end of
the source string before asking the shared unquoter to decode. This
preserves the error reported for an unterminated string containing a
bad escape. The shared pull reader supplies the exact error position
on an invalid escape. Member insertion checks a decoded duplicate
before the colon. The parent stack lives in the tape. A depth check
on value entry preserves the original boundary for empty containers.
Zero coefficients suppress exponent overflow. Nonzero coefficients
use a checked scale adjustment even for i64 minimum.

Each request comparison borrows its workspace independently. The
parser owns the layout and writes a canonical packet or one diagnostic.
The Rust adapter retains the public enums, projects those packets and
forwards the selected error text through Display. Its projection of a
manually constructed Scalar also preserves external number and container
tags. No JSON reader or serde derive runs in that adapter. Rust still
allocates the public tree and the loan buffers. The ABI uses u32 slice
lengths and indices. Large trees whose tape or packet cannot fit that
representation have no segmented fallback. The adapter assumes a
successful size conversion and sufficient memory. Those limits and the
Rust projection are reasons for conservative partial credit.

For faults, K uses separate byte tries for call names and fetch
prefixes. Method restrictions are subordinate to prefix length. A
selection opens one delivery. Admission alone consumes a counted
response. A refusal returns the first error without spending the
rule. Replacement and pass enqueue retired slots. The bridge takes
the diagnostic if requested, then asks K to free the response and word. The
K counters measure actual insertions and lookups, including the extra
lookup made by the original seeded case. A table's method pool, trie
and row history grow through the run. Slot payloads can be freed early
but the table still retains offsets for retired rows. The synchronous
door runs inside the existing Rust mutex. Rust supplies backing loans,
projects a response for the door, retains work and hit values, exposes errors and the
carrier counter and projects contract and engine tags. The remaining
driver and resident writers still consume these Rust collections.
Replacing the entire resident is outside this group's evidence.

## Reuse

The build checks text, number, radix, fields, pull and json byte for
byte against the newest base snapshot, 006 for this run. The syntax
declarations, lexical helpers, debug ranges, display and failure-line
provider are copied unchanged from contract/syntax. The check compares
every scalar alone and after an ASCII letter against the pinned Rust
debug spelling through the K answer formatter. The checks group uses no substitute Exact3
dependency function or private Unicode table. Local K code
covers the session-specific decimal normalization, key order and
single-byte diagnostic spelling. The engine receives typed values at the boundary. See [the interface](checks/README.md) for lifetimes.

## Differential evidence

The Rust example links the stock crate. For table access it also
compiles the unchanged private source. The extractor reads the
fault-law and test-driver inputs and the Notes fixture. It records
the actual Rust reply and contract step for each failure kind.
The frozen corpus contains 152 reply and step vectors, eight law
vectors, five stateful traces, three response payloads, 77 parse vectors and 31 request
comparisons. The instrumented counters themselves are cfg(test)
and can only be read by the integrated tests. The K suite adds eleven
checks for internal limits, ordering, malformed tags, releases,
retries, signed zero and stale completions.

The deterministic generator uses seed 0xBEEF00D. One million calls
per entry cover Body::parse, parse_expected and matches_request. The
first two take strings. The third accepts arbitrary bytes, including
invalid UTF-8. Results comprise 349,018 successful parses, 578,732
invalid inputs and 72,250 unsupported values. Request comparisons
produced 698,087 misses, 247,019 matches and 54,894 errors. The
generator compares status, bytes and error text and reports the first
difference. Its direct FFI run is native. The frozen vectors are also
exercised on the sanitizer, Pilot and wasm32 builds.

The [seed list](checks/oracle/seeds.tsv) covers concrete K branches.
The [adapter probe](checks/oracle/skip.rs) compiles a separate copy of
the bridge beside the stock crate and returns a default result before
one generated K call at a time. All 22 omissions were detected. The
normal integration uses the generated bindings unchanged.

I initially sampled four faults per local implementation file with kmutate,
one worker and the default seed, using `./check.sh replay` from the
copied checks directory. The [20 outcomes](checks/oracle/mutations.tsv)
include 19 refusals and [one equivalent change](checks/mutation-survivors.tsv).
The cursor returned after appending a nonempty prefix at zero is either
the prefix length or -1. Changing its negative test to include zero
has no effect. The first debug sample exposed a missing private test.
A quote always starts a JSON string, so the parser never reported
it as an unexpected byte. An explicit short and exact loan for the
byte formatter now detects that change. I reran the same sample.
This is a sample. No exhaustive mutation claim follows from it.
The single-file invocation from checks uses the following form.

```sh
kmutate body.lsrk --root . --run './check.sh replay' --max 4 --jobs 1 --out "$TMPDIR/body.tsv"
```

## Regressions and cost

The first integration attempt ran into socket path lengths and was
interrupted. Its [partial results](checks/oracle/first-run.json)
include the original failures. A shorter TMPDIR and explicit offline
CLI prebuild allowed both complete suites to run. The
[intermediate overlay](checks/oracle/short-path-run.json) and
[stock control](checks/oracle/stock.json) retain the next failures.
The named-host Notes subprocess prints a libtest summary into its
parent's failure output. The origin_session child for the relative
app also prints a passing summary directly to stdout. Counting just
the nested failures previously included an extra pass. The parser
now separates every filtered summary before totaling the unfiltered
suites. See checks/oracle/test_counts.py. The [latest run](checks/evidence.json)
includes the commands, full failure lists and differences. See
[blockers](BLOCKERS.md) for integration and Lean details.

The [paired baseline](checks/bench.json) alternates two implementations
of eight owned failure messages. Each measured sample covers 160,000
replies. After two warmups, eleven triples had medians of 29.25 ms
for Rust, 56.41 ms for K and 34.49 ms for the Rust control. The median
of paired percentage differences was +78.3% for K. Each standalone
process peaked at 1,572,864 bytes RSS. This includes the FFI call,
name validation and message projection. It excludes general session
startup. The noisy Rust control and high machine load make this a
baseline for the coordinator to repeat.

## Source snapshots and edits

A snapshot keeps a sorted table of public names and separate byte storage.
Insertion, search, replacement, text eligibility, revision calculation
and the order of stale-selection checks run in K. The host revision
closure is extracted without edits from the vendored session/host launch
provider. The local ses_src_digest stands in for session/src/lib.rs
until the launch group publishes digest. It hashes the base revision
and the little-endian lengths, public names and file revisions of extra
entries. The compiler provides the reached graph and parsed spans.
The Rust adapter retains a path slot per row. It no longer mirrors
the text or per-file revisions. A replacement checks free space plus
the size of the outgoing segment before moving any byte, adjusts
all later offsets and appends the replacement. Repeated edits use
storage proportional to the peak live graph. A replacement near the
front can still move most graph bytes. The one-loan u32 bound remains.

A K cursor yields app.contract before the other contracts in name
order. The parser supplies spans. The uniqueness test compares only
parsed uses and requires exactly one match at the saved offset.
The anchor search refuses a second matching literal across any two
contracts. A relative name walks ancestors in order. K decides when
to stop and when to ask for a manifest. The base pull reader and
unquoter consume the full JSON value and retain the last top-level
name. They reject invalid trailing bytes even if a string appeared
earlier. A generation pass compares those names against the same
serde_json::Value operation on one million documents.

The clipboard oracle reads the real standard-module fixture and requires
a pinned declaration outside the app root. Another eight edits cover
reordering, invalidating a revision, replacing an existing entry and
path extensions. Identity vectors compare the entire declaration, direct
call and enclosing caller after both accepted and refused movement.
The reader mutations that first survived changed a text check, the
equal-revision shortcut and a zero-length path. Separate regressions
now reject all three. No session code executes in the two style tests.

The [range benchmark](sources/bench.json) exercises 100,000 lookups
across 32 lines of UTF-8 with CRLF, consecutive newlines and non-ASCII
text. Eleven triples gave median Rust, K and control times of 50.38,
117.06 and 49.90 ms. Peak RSS was 1.5 MiB on either side. K checks the
UTF-8 loan on every call. Rust already holds a validated string.

The source adapter is compiled next to stock Rust in a disposable
release example. Its fixed seed drives one million revisions, text
lookups, checks against the previous revision, resolutions, spans
and forward or reverse edits. It compares all identity fields and the
typed errors. A byte suffix separately exercises all 256 final byte
values, including incomplete UTF-8. Each used FFI entry is omitted in
one child process. The parent requires the trace of the omitted call
and a failed assertion or panic. A normal run brackets those children.
A two-wrapper app is necessary for the engine to return the enclosing
use records that test this bridge.


## Mounted sources and file checks

The reference generates 48 combinations of row keys, ordinary,
missing and builtin declarations, instance presence and use IDs
(including zero). The K replay checks the refusal bytes in order.
The adapter differential compares each full successful Identity
as well. The original Rust module is also included unchanged in
the example so its private advance_graph, contract_revision and
read_contracts methods serve as controls for the same graph labels,
changes and overlays.

A fresh mutation sample exposed a missing unfinished array, a
top-level string and an index containing the count without the byte
cursor. Those cases are now in the suite. A nonterminal pull event
must advance the cursor. The only reachable completion with no
advance has already returned. The [ledger](sources/mutation-survivors.tsv)
explains why relaxing that defensive comparison cannot change a
result using the current shared reader.


## Combined replay

The archive holder key uses the capability kind ordinal plus one.
No ticket or generation value means absence. An independent flag carries
the generation option. This agrees with the existing SesCapability
layout. No record name or field changed. One declaration provider
serves archive and waits as well as the lead groups.

The join copies dependencies before assembling group bodies. Repeated
vendor entries in sources.order become public import providers. A
scratch regression exercises a nested import with the same basename
and different bytes. The assembler refuses the conflict. The joined
replay uses the checks, sources and editing renderers, archive traces,
private pool and churn cases, waits revisions and plan boundaries, and
carriers wake, startup and channel cases. All 889 tests use one archive.
The archive churn cases require a larger Pilot budget and the wasm suite
reserves a 1 MiB stack. The production library builds with its default
stack. The unfiltered Rust adapter routes checks, archive, sources and
editing over one generated interface. Linking the other exports gives
no integration credit for the corresponding Rust bodies.

The waits Plan reader requires a locally visible UTF-8 validator to
certify no_alloc. The imported form failed on both plan_utf8 and
plan_reader_str. The first six-group assembly also had duplicate public
grammar exports and missing private declarations. The root now compares
each syntax file shared by checks and waits, includes the matched bodies
once with the raw lexer and uses the complete base closure in scratch.
See BLOCKERS.md for the two-file reproduction. Vendor files are unchanged.

## Checked writer

The stage controller retains progress in seven u32 words. Successful
creation transfers cleanup of the temporary to the edit. A write error
or the first preimage mismatch retires the temporary and claim before
the open file closes. A staged edit closes the file first, then waits
for commit or cancellation. A second preimage read precedes rename.
Missing source files and unequal reads produce Moved. Missing candidates
produce Failed. An unsuccessful removal during cleanup cannot replace
the first error. No directory sync was added to the stock protocol.

The stock oracle links exact-session and includes its private stage
module unchanged. Both runs use a fresh HOME for the machine registry.
Only the private directory name and current process ID are normalized.
The reclaim fixture changes the process identity of a stored holder.
The unmodified Rust test uses a real child process. The host still owns
the registry, process identity, permissions and path handles. Session
delegates claim and release to exact-session-host. The K lease module in
that crate has private writer and launch dependencies and is outside
this archive. No independent lease implementation was introduced here.

The stock range oracle includes the original private functions verbatim
and the actual expression that constructs the candidate. K validates
byte boundaries, recognizes Unicode whitespace through base snapshot
006 and emits signed, LF-terminated diff rows. The caller converts each
row to a Rust string, preserving CR and embedded NUL. The input corpus
includes U+2028. Python splitlines also split that character inside a
JSON string, so the renderer now splits on LF alone. The generated run
compares cuts, line starts, removals, candidates and diffs on one million
inputs. An independent sample rejected all 12 staging mutations and
all 12 range mutations. The timing report includes allocator cost for
the Rust Vec of lines on both arms. For 50,000 calls the medians were
22.65 ms in Rust, 40.62 ms in K and 21.91 ms in the Rust control.
Both processes peaked at 1.5 MiB. All three benchmarks took place under
heavy shared load. In particular, the absolute timings changed widely
between compiler runs. The samples do not isolate compiler effects.

## Component call index

The unmodified private Calls implementation serves as the reference for
the authored map. The oracle takes the generated Badge source directly
from edit_component.rs. It checks every returned attribute loan by
pointer and verifies each input visit count. This covers the lookup in
the original component example. Resolving a binding through a compiled
use, choosing its writable argument and reproving the edited plan still
rely on Rust. Plan lookup and the AST loans remain outside the K index.

## Joined Cargo control

The workspace lists playwright-core 1.65.2. The original workspace
had no installed module. The waits group identified the pinned Bun
cache entry. The root check verifies its name and version and links
it in the private control. The same link remains present for the
adapted tests. No package was installed. Five web fixtures now pass
on both paths. At 0b618a2e6 the joined adapter covers the 31 edit tests,
six archive tests, four fault tests and pinned source test. The tests
run unfiltered with the two packages. The comparison excludes the filtered
origin_session and named-host subprocess totals. Both runs
report 11 top-level session failures and six verifier failures with
empty set differences.

The calls mutation sample found one unused private return. See
editing/mutation-survivors.tsv. Changing the binary search condition
from less-than to less-than-or-equal led to a non-advancing loop. The
optimized and sanitizer workers for that one mutant were stopped by
PID. The tool counted it among 11 refusals. Only ten of those eleven
finished without intervention.

## Carrier controls

In the first run at 513a16a27 the carrier writer's stock and linked
public observations matched. Both complete session runs had 427 passes,
16 failures and 73 ignored. The writer's report includes four passing
child summaries and one failing child. Both JS carrier runs had
14 passes and 40 failures, plus a filtered child failure. The default
Exact tools location lacked esbuild. The native esbuild 0.28.2 and
TypeScript 7.0.2 packages were already in the local Bun cache. The lead
links those tools in scratch for a full rerun. See [the initial
output](oracle/runs/carriers_without_ts.json).

The carrier check passes a test thread count through the environment.
Libtest then prefixes a child's first message with its test name. This
caused the three close and two notebook failures in addition to the 11
session failures. Using the same binaries and setting the concurrency
flag on the parent alone restored all five cases. On both paths, the
two whole targets had 270 unit passes, three unit failures, 17 ignored
unit tests, six notebook passes and one ignored notebook test. These
are supplementary counts. The unmodified group check remains red.
See [stock](oracle/runs/stock_children.json) and
[linked](oracle/runs/rung3_children.json).

The repeated and unsolicited answer test from the earlier isolated pipe
timeout passed in both full session runs. The group still reports two
partial files at rung 1. The lead leaves that claim with its writer.

With both pinned tools linked in scratch, the [earlier carrier
adapter](oracle/runs/prior/carriers.json) and its control each passed
52 of 54 JS carrier cases. The [full totals](oracle/runs/prior/carrier_totals.json)
show a difference in the two failing sets. Both lacked ../../runner.
The stock account test saw an empty string instead of signed-out.
The linked module-only binary had 1,035 writer-backed symbols instead
of zero. This comparison belongs to the provider at 513a16a27, before
the launch and inline changes at 7ed7c602af.


## Response storage under compiler update 6

The original overlay held a Vec of optional Reply values and rendered
words. Replacing a rule cleared that Rust slot. The K table now owns
payload allocation, header order, the written prefix and reclamation.
The backing loans contain only words and bytes. A first-fit free list
checks the two capacities independently. Under the table lock the
adapter lends each header pair without cloning a Reply. Only a
delivery builds that value. A header can be empty, repeated or contain
non-ASCII bytes. K reads no field until the last pair is installed.

The stock oracle delivered three replies in sequence to the same URL.
The inputs include a zero status, a maximum status, an embedded NUL,
a repeated header and a Unicode value. The K replay compared each
field to the stock reply. A separate exact-capacity test replaces the
rule, drains it and reuses the same block without growing the loans.
The skipped-call probe now checks all four storage operations alongside
the existing 18 calls. Rust still holds the mutex, the published hits,
the errors and the carrier count. A single loan is bounded by u32 and
the free list retains high-water capacity through the run.

The separate payload sample used the same replay command and
`--max 12 --jobs 1` on payload.lsrk. The [first sample](checks/oracle/payload-initial-mutations.tsv)
missed five changes. The single-slot test could overwrite the first
block, the only oversized header exceeded both capacities, no input
reached the last representable word or byte cursor, and no release
passed an out-of-range slot. The added assertions open two slots,
shorten each loan separately and compare a virtual allocation ending
at u32::MAX with one ending a unit beyond. These refusals need no
giant allocation. The [same twelve changes](checks/oracle/payload-mutations.tsv)
then failed the replay. The expanded private storage test passed in
the standalone 287-case replay on all four arms.

## Linux comparison on 335a4d45

The first stock link failed on build_why. The linked session and
verifier runs completed with the shared archive. After reclaiming
finished executables in scratch I repeated the unfiltered stock
commands through the same integrated function in a fresh tree with
the same browser link. checks/evidence.json contains the interrupted
stock attempt, the completed stock report and the original linked
report. The two failure multiset differences were recomputed against
the completed control. Both were empty in both packages. The stock
and linked counts are 432, 11, 73 for session and 114, 6, 16 for
verify in pass, failure and ignored order. All four fault tests
passed with the stored responses in K.

## Refreshing the mutation samples

On 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039 I repeated the samples with one worker per command,
the default seed and frozen replay. The per-file reports include
[checks](checks/oracle/mutations.tsv), [stored replies](checks/oracle/payload-mutations.tsv),
[sources](sources/oracle/mutations.tsv) and [editing](editing/oracle/mutations.tsv).
The check samples use their own root. The sources and editing commands
run from the session root so the copied scripts can find the shared
types and environment. The sample sizes were four for each original
checks file, twelve for payload, six for shift, eight for each other
source file and twelve for each editing file.

The 106 changes produced 102 direct refusals, one stalled loop and
three equivalent changes. For the call lookup at line 44, the change
to `lo<=hi` again stalled. A 115 second limit stopped that replay's
processes by PID. The outer tool recorded a refusal. The other three
cases are explained in the respective mutation-survivors.tsv files.
The timing column includes any wait for a scheduled join or the
stock retry. It is unsuitable for performance comparison.

## Archive browser status

The first 335a4d45 reproduction printed `browser unavailable` from
archive/oracle/check.py. Its optional relative lookup for the lead's
browser helper missed in the isolated group tree. Before running that
check the lead had already staged the browser in the stock source.
I verified that the actual archive Cargo workspace contained the
same link, resolving to playwright-core 1.65.2. Running the helper
on that workspace returned `workspace`. The unmodified group output
retains its original label. Subsequent staging copies the helper into
place alongside the archive directory. oracle/test_index.py checks
that the helper is present and the lead evidence is absent.

## Carrier rerun on 335a4d45

The audit revision at 7ed7c602af, merged with compiler update 6,
matched all 19 public observations. With the same tool links the
JavaScript carrier test passed 53 of 54 cases on each path. The raw
[carrier report](oracle/runs/carriers.json) includes the missing
runner, Caltrain and hourly diagnostics. The [package
totals](oracle/runs/carrier_totals.json) retain the passing module
and login test lines for both binaries. This run changed both the
compiler and the adapter since 513a16a27. It cannot isolate the cause
of the earlier symbol count. The concurrency issue still reproduces
and the supplementary targets gave the same counts as before.


## Six-group verification on 335a4d45

The six groups ran in GROUPS.tsv order. I checked the implementation
and dependency digests of joined.json against suite.json. I then
verified each published report and reproduction against the digest
in evidence.json. I included the completed retry of the failed stock
link in the lead entry and ran `./check.sh --collect`. It returned
1, as did the full command. Sources and editing passed. Each other
group completed and retained its failing Rust results.

The local evidence covers 23 published paths. Twelve groups have
86 paths awaiting a first publication. Of the 23 paths, one is a
complete source and four are replayed tests. Twelve are partial,
including the waits integration test at rung 0. The remaining six
are untouched. These counts give no credit for a host-side body
executed by the comparison harness.

## Worker registry and paint ingress

At b6a8643bd7 the three most requested available groups each had
two direct dependents. I reserved jobs before adding its first file.
It feeds host_edits and launch. The five published paths are unchanged.

The handle table replaces the private BTreeMap with an insertion
ticket and a separate sorted permutation. Insertion shifts only the
permutation. The ticket stays valid when the next string sorts before
earlier strings. For example, open-10 precedes open-2 even if issued
later. The sorted index determines which live work blocks a host.
Wait rows refer to tickets. The three-word header tracks the unread
suffix and retained prefix. A scan moves a retained row only to an
earlier or equal slot. Both cursors reset only on the final zero.
The channel projection consumes one sender per nonzero event.
A worker that completed exactly at the deadline wins even when the
actor wakes later. A late verdict preserves the frozen stage. A live
timeout asks for the current stage. Closing drains replies with Closed.

The paint row stores the full host and target identity. A style edit
with no test ID differs from one with a present empty ID. Token aliases
use the path and the resolved declaration span. All spans come from
Span::at with source ID zero. A barrier drops the predecessor and the
parsed design. K checks the previous weak reference's liveness before
authorizing a cache hit. The host atomic operation reruns the K transition
if its compare fails. This prevents a newer request from superseding an
already publishing permit. The original queue tests still count both
the read attempts and the unsuccessful supersession attempts.

The local ordered index and wait queue are session-specific. The
unchanged base snapshot 006 supplies decimal digits, byte comparison,
UTF-8 and Unicode whitespace. No new dependency stand-in is involved.
The Rust oracle calls private owners from child modules in a scratch
copy. It records admission, sender delivery, error bytes and order.
It also records permit observations and sends actual edits through
Ingress. See [the projection rules](jobs/README.md).

The first 12-fault paint sample accepted a change that reused the
previous design when its host had the new host as a proper prefix.
A new test goes from web#b to web and also checks web#c. All twelve
faults were rejected on replay. The handle sample rejected ten of
twelve. The two equivalent outcomes and their input contracts are in
[jobs/mutation-survivors.tsv](jobs/mutation-survivors.tsv).
The samples used 335a4d45, one worker and the jobs replay command.

Seven paired process samples each checked one million host paths
over a fixed set of 16 strings. The median time was 21.17 ms using
Rust Path::components and 7.93 ms using ses_handle_valid through
the generated ABI. Both accepted 562,500 strings per sample. Median
peak RSS was 1.5 MiB for each process, with one K peak of 2.25 MiB.
These samples ran on a shared machine and cover just this predicate.
See [jobs/bench.json](jobs/bench.json).

## Source path and writer adoption on 335a4d45

The first inventory uses GROUPS.tsv as the authority for crate ownership.
A line count is the sum of unique paths on that line at publication.
Counts overlap across seams. An adopted interface has a real caller.
Only a coverage change counts as a freed file. The two test-only partial
rows have platform or timing blockers. The Contract compiler dependency
of condition.rs belongs in NEEDS.md.

The first slice moved the writer's retained paths, preimage, replacement
and both lease names from Rust into K. The Rust host now projects a
SesStaged image and the seven-word operation state. I compared
Path::with_added_extension on trailing separators, dot components,
dot-dot, hidden names and other Unix bytes. A new oracle observation
checks the implicit holder, resource and release in the real registry.
The 63 existing observations matched, including 14 filesystem traces.
All 71 editing cases passed on four builds. Both omitting and replacing
each of 15 binding results changed the observed behavior. All 39 targeted
faults were refused. The broad samples rejected 32 of 36 changes after
adding the missing boundaries. The remaining four outcomes are explained
in the two mutation-survivors.tsv files.

The first joined build refused unused imports when the consumer's whole
test interface went into the production entry. The entry now imports
only the operations used by production. The separate suite imports
the full tested interface. Native O3, ASan/UBSan, Pilot and wasm32 passed
964 cases. The added negative test also checks precondition trap 4 in
both native builds and a Pilot contract violation.

## Source index

The numeric row module passes SesSourcePath ranges across files.
The consumer gives the K index two initialized loans. Its path lookup
uses Unix components so it treats an initial relative dot differently
from a dot after an ordinary component. Path storage keeps the exact
original spelling. The typed probe inserts at the head, middle and
end, replaces with longer and shorter keys and tests an empty key at
the end of the used bytes. A malformed index must return trap 4 before
writing. The native harness compared 132,496 component pairs with
Rust. The independent wrapper probe compared 10,000 inserts and
replacements with Rust and checked both exact-capacity boundaries.

The first component mutation could repeat the same root forever.
I stopped its two native test processes after confirming the altered
condition and added a forward-progress check. Additional cases now
cover appending an empty path and violating the used-byte precondition.
The final two samples rejected all 24 changes. The first independent
source check required grouping the native imports before declarations.
The combined entry already grouped them. The 549c1a092f joined check
passed 968 cases on all four arms, including the updated archive and
carrier cases. Native and wasm32 also ran the typed probes.

## Ranked path adoption

In authored.rs the adapter now gives ses_sources_path_add the rank and
insertion mode from ses_sources_accept. The indexed spelling replaces a
Rust path vector. ses_sources_path_rank resolves names by path. The
adapter borrows a Path only at the API boundary. It retains graph
discovery, parser spans and typed identity assembly. The row stays
partial. Rerunning the adapter with a fixed zero result for one shift
was inconclusive because the correct answer was also zero. Substituting
a distinct answer after each K call now distinguishes all 23 calls,
as does skipping each one. The independent suite matched 245 vectors,
250 cases on every arm and rejected all 45 targeted mutations.

## Parsed file bindings

A capture lends the edit groups one arena of source ranges and Contract
tree handles. Rebinding replaces the previous tree only after validating
the extent. Two rank guard mutations were redundant with the first
lookup. Negative consumers exercise both guards and the tree guard.

The full joined build passed on both targets. The combined replay passed
964 group tests and six shared tests on O3, ASan/UBSan, Pilot and wasm32.
Separate consumers keep the large archive test frames off the borrowed
arena graph. See BLOCKERS.md for the two rejected builds. Run
`./check.sh joined` and `./check.sh k-only` for fresh builds.
For a publication with no production import yet, `./check.sh seam`
reruns the shared consumer on every target. It rebuilds the group
sources and replay text in scratch, requiring the same hashes, compiler,
provider set and counts before carrying forward the group results.
The default check never uses this shortcut.

## Publishing the other interfaces

The [40 interfaces](SEAMS.tsv) refer to 5,822 distinct lines. The first
two adopted calls for the writer share one file. Counting every
interface separately would include the same 133 lines three times.
The accepted name offset starts after two header words. A path store
uses (offset - 2) / 7, while a path lookup returns rank + 1 and reserves
zero for absence. The source consumer tests both conventions.

A caller places a mapped node, source binding, target, ID, call site,
hit or error in its own arena. That arena stays inside one invocation.
For later calls, use retained byte ranges and the owner's generation.
Known operations for visiting calls, formatting target names, requesting
compilation and admitting a delivery have private function parameters.
A stored process or module choice retains a tag and resolves it with
match. The test driver can settle the same fault ticket only once.
The provenance reader checks both the snapshot and the request serial
before accepting an engine reference. The reference itself belongs to
the engine. See [the requests to other owners](NEEDS.md).

The final shared consumer has 41 portable cases and 56 deliberately
invalid native and Pilot calls. It checks row borrowing through the
Rust and Node bindings as well. Across 39 K modules, 316 changes were
rejected and [seven](shared/mutation-survivors.tsv) were equivalent.
Three changes to body_view initially survived. The added cases
distinguish a count larger than the tape, a misaligned node and a
byte extent outside the data. The final body_view sample refused all
eight. The 12 path wrapper changes were refused. Ten of 12 storage
wrapper changes were refused. A u32 process id cannot be negative when
widened and base_digits cannot return zero. No original layout changed.

## Joined library identity

The leading group and jobs reused a Cargo target across scratch trees.
Two nested bindings packages had the same relative path. A stale
build script linked the earlier archive. The first repair selected
the manifest directory at run time, but the cached executable still
contained the earlier path. Both [linker failures](checks/oracle/stale-link.json)
are retained. The installer now names the package and static library
from the archive and generated interface together. The overlay still
imports ses_bindings. The generated build output selected session_oracle
and the archive actually linked contained both laser_ses_edit_image
and laser_ses_sources_path_add. The repeat of both unfiltered suites
matched the stock failure lists. The browser case passed separately
on both paths.

The run begun with three shared tests was stopped after sources, ahead
of a second automatic sweep of unchanged waits code. The writer's
previous 293 mutations were reproduced on 335a4d45 in ecd0d75589.
The lead checks the digest of the code, vendor tree, shared records,
test inputs, replay driver and sample. The waits writer's own
summarizer must accept every entry and both equivalent results. The
lead still runs the portable build, all 14 audit edits, generated
workloads, adapter checks and unfiltered gate. A different digest
selects the original group command.

## Update 7 and the syntax document

The merge at e8e8008207 changed the compiler from 335a4d45 to 3214567e
as the earlier unfiltered checks comparison was finishing. I let the
comparison finish, stopped that driver before its archive stage and
started the full command with the new pin. This keeps the library and
all current reports on the same compiler. The joined implementation
digest is unchanged. Lean approved 3,352 sites on each target, up three.
The shared consumer kept 163 approvals. All 1,005 portable cases passed.
Every Laser invocation requests one test file. The lead scripts check
its path, complete status, counts and outcomes in the version 2 report.
The entry checks also cover omitted tests and invalidated native runs.

The syntax owner published shared/document.lsrk in that merge.
editing/attribute.lsrk reads checked spans and attributes directly
from this document using the generation saved with the source file.
The scratch test builds an element with an implicit attribute, repeated
names, an attribute longer than the requested property and a use at
the same position. It checks which authored ID wins after an overlay
redirect, a stale revision, a release, an unrelated file and a missing
file. Only an element at the same line and column qualifies. Both
invalid loans must trap before the stale revision can return.

The editing check tests that consumer with the vendored document and
the real source_files imports. This exercises the cross-file interface
before the end-to-end parser exists. It runs three cases on every arm
and two negative contracts on native and Pilot. A consumer
of cs_ast_span and cs_attr_read must import CsAstSpan
and CsAttrView explicitly even where K infers the type of the result.
The sample on attribute.lsrk rejected 46 of 48 faults. Both survivors
leave additional bounded scans on absence. They are explained in
editing/mutation-survivors.tsv. The K reader has no end-to-end
adapter credit. The Rust parser, Plan bindings and edit proof still
own parts of edit_component.rs.

## Joining transport and the archive page loan

Transport added 101 portable tests and 443 captured client calls to
the group replay. The named test entry constructs the same line,
answer, error and send-failure cases as the group renderer and harvest.
The generated Rust adapter now installs the transport driver against
the joined bindings. Each wasm32 export can grow memory, so the Node
test reads a fresh view after each return. The larger stack used by
archive tests cannot use the borrowed arena link path. Only the test
assembly inlines the unchanged page operations with private visibility.
The production module still imports the provider.

The client log separates aggregate u64 ordinals from page-local u32
indices. Changing the first out-of-range ordinal from inclusive to
exclusive initially survived. Holding a snapshot across a later append
on the same page exposed the difference. All twelve sampled changes
then failed. Another twelve failed for the canonical root operation.

## Session image projection

The engine API defines ImageSize. The consumer, core-engine, validates
a seven-word header and 16 words per report. The API reader packs two
f32 values into its sixth word. The consumer needs their raw bits in
separate words and nine more words from the scene. The new session
projection packs the reported identity and retains a separate resolved
slot. A scene node and a layout slot can both be zero and can have
different generations. Reusing the reported identity as the slot would
write to the wrong layout object.

The test builds the unchanged engine API in scratch with its own
assembler and uses the projection owner's image_sizes.lsrk and
image.jsonl. It recovers API reports from all 50 captured batches,
compares each staged row to ea_image_row, checks the entire reconstructed
packet and calls the original primary or companion scene entry.
Accepted operations carry the expected dimension bits and resolve
by input ordinal to distinct fixture slots. For a clear the raw report
retains signed zeros and the accepted optional dimension becomes absent.
The test does not run core-plan's layout turn or change another owner's
coverage. See [the report](oracle/image_projection.json).

An unneeded search limit was removed after the first mutation sample.
A duplicate ordinal test now uses the same operation tag twice so a
clear versus set mismatch cannot mask an ordering bug. The final
sample left only the eight-word header equivalence documented in
shared/mutation-survivors.tsv.

## Recovering the authored declaration for replay

The edit.rs lookup takes a byte prefix of UTF-8 source. A valid start
on the third byte of a line is column three even if the first two
bytes encode one character. I placed an element at the intervening
column as well. A coordinate query finds that element, while the
offset query must reject the split encoding. The source loan begins
two bytes into the pool and includes a CRLF and an ordinary LF.

The fixture uses the syntax owner's unmodified document schema and
opens a real CsAstLease. It publishes two components and a members
component. A use and a later element at the same coordinates check
the node tag, and a duplicate member distinguishes the walk order.
The visitor's depth and failure must be checked separately. Running
out of frame storage must stop the walk before another component can
claim the same coordinates. A successful lookup returns the original
node ID so that cs_ast_span can recover its exact authored span.
The separate consumer has three portable tests and a bad rank call.
These cases exercise the K lookup on supplied trees. They do not
establish end-to-end parsing or complete edit.rs.

Removing the failure check after cs_visit_next survived the first
mutation sample. I broke a child range in the earlier component while
leaving a later matching element in the second. The new case rejects
a search that continues after visitor failure. The repeated sample
caught 23 of 24 changes. An absent members component is already
rejected by cs_component_view. Both member-free cases pass with the
extra provider call. The original early exit remains.

## Editing through the joined archive

The group now stages the Contract lexer, the Plan bytecode reader and
the num and kernel/style Debug writers from their owners. Each joined
duplicate is checked against the copy held by waits or checks. The
private writer selection follows session/verify. No changes were made
to the provider files. The joined production build imports the shared
arena APIs. The large-stack replay embeds those same bodies in the
test module to keep the archive workload's linker stack setting.

The compiler refusal comparison initially differed in four cases.
When the input is an ancestor of the app, PathBuf joins an empty
child and retains the trailing separator. Both captured and ordinary
hosts produce the public outside-app message. The corrected writer
retains that separator. The compiler is asked for canonicalization
only after K classifies the error as an unreadable input.

The header lookahead starts at the beginning of the token sequence.
Synthetic newlines can share a span with the supplied head. A case at
that newline separates strict and inclusive skip conditions. Quoted
punctuation and a colon before a continuation separate the final
delimiter rule from a text comparison. The first header sample caught
11 changes. The repeat caught 14. Both remaining changes leave the
same empty token iteration, documented in editing/mutation-survivors.tsv.

The compiled map and Plan references exercise actual reference methods.
The single-value check covers all 61 opcodes and compares f64 bit
patterns. Alias chains cover settled and unsettled rows, malformed
bodies and both sides of the 64-hop bound. The original component
program supplies the file, node order, authored coordinates and missing
queries for the mapped lookup. The live adapter keeps the source map
and Plan borrowed from the same compilation.

## Proof and overlay loans

The proof oracle extracts both private Rust functions and their nested
attribute removal helper from the pinned tree. The candidate must
preserve every byte before and after the cut. Equal trees alone would
allow comment and whitespace changes. The stock cases also exercise
a change to a nested child. K directs parse, removal on each side and
comparison in that order. The host still walks and modifies the AST.
The empty literal and a cut on an empty string distinguish inclusive
length checks from strict ones.

The compiler callback receives the original path and all unmodified
overlays in order, followed by one replacement. Per-call path tokens
avoid retaining Rust pointers. Byte comparisons on raw Unix components
collapse repeated separators. The path result still borrows a contiguous
range of the original path. The before and after loans are distinct
even when their contents compare equal.

## Literal admission in a compiled view

The Contract CLI projection now supplies the component view resolver
and binding queries. Each lookup borrows the same Plan used for the
source map. The static-ID request uses Contract's
K projection over the engine's K value evaluator. The query fixture preserves the late and persistent variants
and the case where a file is absent. Rust still owns the parsed source
and the live map. The adapter copies the CLI projection fields without
creating a second K schema.

Style uses the owner's scale and role readers and schema vocabulary.
The check compares each source against its owner before selecting the
required private functions. The current num UTF-8 reader and the older
waits copy have different implementations. The style reader's private
symbol is scoped to editing during staging. The owner file is unchanged.
The Contract CLI forma_params row for forma_uses.rs is still untouched.
ses_edit_mention is a local implementation of its names predicate.
It considers nonoverlapping exact matches, rejects word continuations
and excludes identifiers after a hash. Replace it when that port lands.

The compiler refused two negative replay fixtures with LSR1003. A
zero-length loan kept the original array shared while the test changed
the next input. Separate empty storage permits the mutation without
changing the production code.

## Component replacement, diagnostic records and selected callers

Use the CLI evaluator only after resolving an actual mounted node.
The resolver borrows the same Plan projection as origin lookup. An
empty static ID must survive the round trip, so a present value
stores its length plus one in the high word. The engine's evaluator
source also declares two tests. The standalone build keeps those
files verbatim and stages just their implementation definitions.

An origin lookup originally tested only whether a name started inside
the pool and had the requested declared size. A truncated loan could
still reach eq_at. Checking the size against the remaining pool fixes
that case. Two of twenty sampled literal mutations escaped the first
run. The new missing-origin and malformed instruction cases pass on
the unchanged reader and reject the changed guards. Both replacements
of an individual or in the name guard were tested.

An argument edit borrows the full use and the authored declaration
from one Plan. A candidate may be assembled before the caller proves
the syntax, but the signed diff stays unpublished until proof succeeds.
The selection protocol separately verifies the held declaration,
revision, keys, use and caller. A held identity can legitimately have
no caller even when the mapped instance has one. K preserves that
distinction. The range loan on a refusal belongs to Diag.

### Original edit replay

The binding recorder lives at the generated crate root. A first
instrumented Cargo build failed with E0425 because the public entries
live inside ffi. Qualifying the recorder at the crate root allowed
the same tests to run unchanged. The logged returns cover 30 original
edit cases and one component case across 42 entries. This catches a
case that never reached K even when Cargo reports success. A missed
call within a case still needs the individual ABI fault checks.

The new candidate tests also distinguish the end of a valid expression
from a truncated alias. Checking the name span before eq_at lets the
entry reject a bad byte loan before comparing a single byte.

### Recorded edit admission

The application can replay an admitted edit when the same file also
contains a computed test ID. This is different from fresh admission,
where the computed site can still veto a single literal. The replay
selector consumes the ordered candidate projection and clears every
unused name request. The position selector reuses the writer's
preorder spans and distinguishes a byte start from a mapped line
and column. Duplicate literal IDs remain accessible by source place.
The linked Rust syntax tree still supplies parse results.

### CSS admission

The style row provider now supplies ks_rows_takes and the matching
relative policy, replacing the local F32 list. Codecs here use two
different numberings. Schema F32 is 2 and the style row adapter's F32
selector is 1. K also calls ks_rows_scan and ks_rows_unsets, carrying
the returned byte cursor across writes. The runtime style object,
platform metric lookup and individual set_dynamic operations still
come from kernel/style. The role and shorthand control decisions
are tested against the Rust style_text body and its write outcomes.

### Restored spelling and compiler ranges

The original undo reader parses the design once for name resolution
and again to recover the authored text. The K implementation reuses
the declaration offset in the same packet. The eight vendored Forma
files are byte copies of the provider. The scratch build selects the
grammar and name index declarations alongside the existing schema,
number and style providers. Duplicate names, an explicit dial and an
explicit token with the same spelling exercise different outcomes.
Contract source positions use byte columns. The returned diagnostic
reports a character column. A two-byte initial letter on the second
line reveals an accidental conversion in either direction.

### Preflight and held overlays

An invalid source can produce a Compile refusal during the initial
lookup. Using the refusal variant alone would incorrectly attribute
two syntax errors to the final preflight. The harness independently
queries location and entry admission on the same captured bytes.
The mapped comparison includes a duplicate overlay at the edited
path, a broken staged design, an unrelated publication path and a
borrowed session. Only the fixture root is normalized in diagnostics.

### Structural proof

Contract's cs_file_cleared_equal serves retained compiler inputs. It
keeps source coordinates and excludes loader designs. Session's proof
needs different fields. The adapter exposes the normalized file with
the frozen field names, including both design fields. The projection
excludes private expression occurrences, just as Span equality does.
The K comparison checks string boundaries as well as payload bytes,
so a shifted split of the same concatenation changes the result. The
number comparison follows PartialEq even for signed zero and NaN.

The early notice mutation run failed before seeding because the
focused source lost two inferred record imports. The reducer now
preserves the two declared types required by ses_refusal_empty. The
same focused source then passed. The full command stays in the runner.

### Compiler and timer observations

The timing sink is process-global. The oracle gives a child its own
temporary sink and reads the event after each call. Success and
failure use different rules for lookup and compilation. An absent
event is observable even when the candidate text would be empty.
The graph compiler is borrowed separately for each preimage. Its
K request includes the next source index so skipping a file cannot
be mistaken for omitting the design overlay.

### Stable target selection

Two declarations can start at the same location in the compiler map.
A comparison of surviving spans alone would miss exchanges between
them. The retention probes give every input a separate ordinal in
its otherwise unused diagnostic position and compare those ordinals
after the original retain expression. The adapted path uses the same
inputs and calls the live K compactor.

### Cross-group providers at 9103dc16d5

The inspection property reader and the editor have different immutable
schemas. Their ROM sizes differ by 360 source bytes. The assembler scopes
the inspection schema and its users in scratch, preserving literals.
The host writer, identity reader and three engine modules occur under
multiple owners. Their bytes must match before the assembler keeps one
copy. The test image includes the source-file arena definitions alongside
the other arena providers to permit the larger wasm32 stack.

Origin and hosting each published an isolated test against aa4e82d684.
Origin's owned copies of directories and startup matched that commit
byte for byte. The independent group runner verifies their hashes.
Hosting's table sample binds the earlier checkpoint-based lookup. The
lead retains those exact bytes in vendor/session/host_edits for that
isolated check. In the combined graph, oracle/origin_scan.lsrk keeps
the retry bit with origin and loans the other three fields to the
current transport scanner. oracle/checkpoint_splice.lsrk resolves the
first matching checkpoint, including a zero splice. The separate
point-based visit operation still belongs to host_edits. The older
group evidence cannot attest to these two joined operations.

### Retained launch resources

The prepared collection row keeps the compiled collection, app ID
and native data path under one epoch. The first test compared just
the returned handle on a stale take. Two changes to the cleared flags
survived. The test now compares all six fields. The suite test exposed
two untested upper bounds. Publish the ticket number only after the arena
accepts the row. A synthetic saturated owner rejects another clone.
The repeat run caught all 40 sampled changes in both modules.

A cross-module consumer inferred SesAppPlan for the local variable
and missed the type import, producing LSR0203 followed by invalid
assignment targets. An explicit type on the variable makes the consumer
import the frozen layout. Keep the two modules aware of the original
plan pair so no consumer needs a second representation.

### Parsed source bindings and diagnostic columns

Bulk construction from an iterator changed which path spelling was
observable for repeated equivalent keys. The new reference extracts
the actual insertion statement. The K table keeps the first path and
last tree at each rank. Twenty original editing tests requested this
table in the linked session. The Rust side retains indexed loans to the
parsed documents and transfers the selected tree by ordinal.

A seed intended to perturb diagnostic columns matched spelling before
compiler ranges. The dedicated spelling test had line and column both
one. The random binding comparison checked the whole diagnostic, but
that comparison had run with the intact library. Reusing the three
mounted Rust spans makes both coordinate substitutions observable in
the K replay. The compiler assignment now has a distinct seed.

### Driver event loans in the session test build

A combined module with the driver hit arena compiled on both targets
and passed the native replay. The archive test needs a larger wasm32
stack, and that option rejects the driver import of a mutable hit
arena. Moving just the hit helpers into the test module, as for the
other arena providers, passed the small wasm32 append and read test.
There is no change to the production library, the hit representation
or the archive test workload.

### Selection identity at the edit boundary

The original projection compared file names, row keys and use numbers
in Rust to make the fixed selection table. The adapter now projects
each option as a length plus one and its original bytes. A zero length
word means no value. Key lengths preserve element boundaries even for
keys containing NUL. The K reader checks the enclosing lengths and
the end of the packet before publishing any handle. It can compare
the projected lists directly, since the Rust loan is typed and every
key has one canonical little-endian length. Eight fields bound the
scan. Three independent namespaces allow the same numeric handle for
a file and a use. A second projection after graph resolution preserves
the first two path ranks. The oracle compares all eight ordinals with
the old projection independently of the final diagnostic or caller.

### Command close findings

The reference example links exact-session and includes the two private
definitions verbatim from cli.rs. It scans every said call in the
original closed.rs test. The additional rows cover all five outcomes
at once, maximum integer widths, an empty store refusal, a NUL and
Unicode. Each vector stores a complete serialized Diagnostic list.
The Rust comparison reconstructs the list solely from the generated
bindings and compares the typed fields. The K replay independently
checks the cumulative text and word ends, exact capacity and one short.

The summary shares the same cause ordering and sentence writer. It
provides the newline-separated edit messages that origin's temporary
test function emits. The shared Diagnostic record from exact-diag
and snapshot 007 decimal writer and validator are vendored unchanged.
The private adapter borrows the loan for one call. No result rows or
temporary text are retained across commands.

### Clock histories

The capture reads the clock arguments from scroll_clock.rs and
wait_conditions.rs in source order. The original handler runs in a
directory without app.contract so an admitted interval reaches the
missing-app result and an invalid interval stops earlier. A second
view returns the parsed option from the original match expression.
The separate time reference calls exact_session::cli::clock_time
on real Turn values. It includes a refused firing, an unaccepted
seek, negative zero, gradual underflow and rounding above 2^53.
The K comparison checks all 64 bits. The first 97-vector run was
interrupted during mutation checks to add the unsigned negative
zero case. Only the subsequent 98-vector run supplies evidence.

### Command outcomes and diagnostic fields

The work reference covers 27 structured Work values. It includes
arbitrary bytes, incomplete multibyte sequences and invalid continuations.
Base 007 exposes the exact rejected length from base_scalar. K emits
one replacement for each malformed subsequence. In a first mutation
sample, removing the break for a truncated scalar left the offset fixed.
I stopped the spinning native child. The tool records a refusal on line
15 of the first sample. Disregard that entry. A loop bounded by the
number of input bytes makes a changed truncation rule observable as
extra replacements on an incomplete multibyte suffix. A second fault
admitted an empty release value. The original invalid case also had an
unused suffix, so a later check caught it. A single zero end with an
empty pool now tests that condition independently.

The remaining settlement rows carry compact result objects and the
printed form of each outcome, including the spacing of cancellations.
The model verdict order and fix strings come from the original K
tags module. The adapter loans the enum ordinal. It does not derive
the diagnostic reason from the verdict. The refusal reference uses
a scripted client returning a typed API refusal to the original asked
function. A missing target uses the original find with a negative node
reply. All command closures and session tests still use their Rust
callers unless listed by the scratch adapter installer.

### Settlement and journal ordering

The original settle runs on a scripted Client in a disposable example.
The harness checks Turns(start), Record(Since(None)) and Outstanding
in order. The comparison clones that same client and checks every call
and the entire outcome against the stock path. For a refused turn the
K handler chooses the last commit with the same index, even if a later
entry names a different turn. For a delivered reply only the matching
ticket may contribute a nonaccepted delivered verdict. The ordered
work scan preserves duplicates.

The vendor copies match session/api and model. The API commit writer
uses private JSON helpers. Staging copies those functions verbatim
into a module with the API cursor code and exposes one entry to the
command group. The adapter serializes a typed Commit into its loan.

The first skipped settlement call returned zero and hit the adapter's
invalid-action panic. The fault harness required an assertion at the
binding check and stopped. The new omission returns -1, outside the
range of job words. The check still requires the precise assertion
and the correct source location. Three sampled changes to the short
label checks produce the same result on every slice. See the cursor
bounds in cli/mutation-survivors.tsv.

### Host input and reply traces

The reference calls the original step, on, host_op and hosted
functions. A scripted client accepts serialized records and lends
serialized host answers to the original decoder. Every request is
checked against the expected host and record. The linked comparison
starts with the same untouched script and checks the ordered requests,
full JSON, text and findings. An unexpected cancellation answer and
a subsequent URL error exercise the precedence rule separately.

The first verification of step_fields reported LSR0107 for as_slice
on an editable slice. Passing scratch.take(end) directly fixed it.


### Commands merge at 2eb275736a

The commands writer and lead supplied different signatures for the
same clock, settlement and diagnostic entry points. The writer's
directory retains its original imports, bindings and evidence. The
lead assembler qualifies the other entries when it builds the
combined library and the replay. The combined Rust installer creates
the command policy and connection handlers from the writer's project
function and takes the earlier settlement, refusal and clock bodies
from the lead projection. Both transformations start from the original
cli.rs. Only scratch receives the final file.

The first check could not find ../types.lsrk and the body helpers in
the snapshot for checks. That copy now includes the frozen declarations
and shared modules. Jobs reads the part of Forma wide.lsrk before
forma_edit_agree. The upstream changes are later in that file. Staging
compares this prefix and copies the new upstream file into scratch.
Editing uses current Forma, style and evaluator sources, including the
new routed field on CeFrame. The inspector still has two older private
records. It keeps both records and shares the rest of the model with
hosting only after a byte comparison.

The K join reported LSR0203 for duplicate exports and imports after
the writers adopted more shared providers. The assembled root contains
one copy of the hit operations, the imported Forma reader and the
publication revision operations. Each shared entry requires one
identical definition in both providers. Native imports of the base
providers remain public in their own module. The inlined copy is
private to the session root. The test which lends a work arena stays
in the same module as its callee so that the archive replay can keep
the larger wasm32 stack.

For the test executable, the native linker also loads the independent
base objects. Its symbol table included 38 names defined in both the
replay root and transitive imports. The assembler now qualifies just
those definitions and their local uses in the scratch program, skipping
comments and byte literals. Undoing that change reproduced the input
of all 5,668 group cases byte for byte. The [comparison
record](oracle/history/commands-merge.json) contains the input digest,
the native link diagnostics and the stock and linked library failures.
The separate 55-case consumer uses the original public names.
