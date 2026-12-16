# Apple auth port study

## Sheet end

The first five fixtures come directly from the literal calls in
`tests/sheet.rs`. `oracle/vectors.rs` evaluates the original crate.
The original Rust return owns a string on success. The K entry borrows
a destination, distinguishes cancellation from authorization failure
and writes a full UTF-8 prefix only on success. Its short-buffer refusal
is private to the binding. The typed wrapper can always lend enough
space for the original bytes. A successful copy entails one extra
validation compared with Rust's already-typed string.

The build uses the checked native bindings and full Lean verification.
Partial proof counts describe residual checks, not wrong answers.
The choice to test publication separately follows LLP 0037, “Can the writer
describe its result?”. The port does not rely on pointer width for lengths
or error codes (LLP 0041.004, “One decision before verification”).

## Dependency ledger

* The Exact3 secrets library provides sec_name and sec_wait. Grants
  supplies UTF-8 validation, byte views and the secret-name predicate.
* OAuth provides the callback validator and form decoder. K reports
  denial and refusal by tag. The original dependency
  still defines the public Rust types and runs the session controller
  in integration tests.
* The native Security and Core Foundation interfaces require host
  references. A test double owns its own values, calls and failure
  schedule. No live user credential is a fixture.

## Scope

Measurements cover the named operation in the README. They provide
no evidence about device latency, storage durability after a crash,
or memory pressure on iOS. The experiment does not replace shipping
Rust. No independent review was requested under the lane rules.

## Baseline

The initial [raw pairs](oracle/bench.csv) on macOS arm64 each contain
100,000 calls and a Rust repeat. Both paths requested 25,000 allocations,
800,000 bytes, in the counted Rust allocator. No K heap allocation is
needed for answer. These are cumulative allocations, not peak resident
memory. The time includes the generated K binding and validation of the
returned String. K was slower in eight of nine pairs. The repeat control
varied between 1.31 and 66.38 ms. Host contention makes a relative
estimate unreliable. None of the timings justify a shipping decision.

A second [set of pairs](oracle/bench-9d7587d8.csv) used the assembled
release library from the 9d7587d8 check. K took longer in all nine
pairs. Rust controls ranged from 1.46 to 68.20 ms. Both implementations
again requested 25,000 allocations and 800,000 bytes per batch with
checksum 925,000. This workload has an empty string in both non-callback
cases. The adapter would also allocate space if a cancelled call supplied
a nonempty string.

## Widening the borrow boundary

Grants now supplies the URL authority, punycode, Unicode normalization,
IPv4 and IPv6 logic. The committed copies use the grants lane's current
text and Unicode data plus base text snapshot 006. The secrets lane
consumes the same name validator. The program joins these providers in
the order in `sources` because they share private declarations. Native
public integer record imports alone cannot replace the join.

Before the first integration merge, the local OAuth stand-in validated
the custom scheme, rejected credentials and fragments and compared
decoded field names. Its duplicate check was quadratic in the number
of callback fields. The merge let us remove that implementation.
Only the authorization host needs an IDNA decision. URL scratch space
is caller-lent. The grants provider has finite Unicode work arrays.
Testing a grammar is weaker than proving equivalence to the entire URL
standard, particularly on unusually long international labels.

The K hold routine keeps the deadline policy, state slots, modes,
identity, four-attempt budget, marking and failure probes. The host owns
Instant, errno and descriptor representation. Rust panic or unwinding
cannot be observed as a normal K completion. A rejected permit publishes
nothing and consumes no further host call. A missing update, duplicate add
or even duplicate update causes a new identity check under a lease.

## Reassessment after integration branch update

The integration merge supplied auth/oauth. The local callback and form
decoder were deleted. The current build takes the complete declarations
through oa_url from the unchanged config provider, converting only leading
indentation for the single-file build. It calls role 3 and uses oa_decode
for each authorization field. Ordinary duplicate authorization fields are
allowed. Two redirects are refused even when both match. The callback
validator owns its own duplicate and reserved-name policy.

The first expanded replay printed
`{"ok":false,"passed":583,"failed":28,"arms":["native-o3","native-asan-ubsan","pilot"],"elapsed_ms":287019.714}`.
The oracle emitted code 26 for both InvalidName diagnostics. K distinguishes
an invalid app (30) from an invalid service (26). Inspecting the actual
Rust string changed exactly 28 expected tags, the product of seven
invalid app names and four otherwise valid services. The re-run with
the shared OAuth provider passed all 611 cases. Both validator versions
matched the same one million generated sheet calls, one million answer
calls and one million read payloads. The release comparison checks full
result buffers, including unwritten bytes. Its seed and grammar are in
`oracle/direct.rs`. All 35 named K substitutions were refused in the
first expanded negative suite.

The fixtures cover the original literal sheet ends and launch requests,
plus the Double's status and operation schedule. Error strings include
both i32 extremes. Host scheduling, races, random controller values,
permissions, CF object lifetimes and the Swift doubles require the
unchanged integration runs. Their effects cannot be reduced to the
literal request vectors. The lifecycle tests provide no device evidence
about first unlock. A leased handle owns a descriptor across requests,
so a borrowed integer or fake identity cannot replace the host lock.


## Reproduction issues and limits

An early build of the fixture reader failed with
`couldn't read apple/auth/examples/inputs/../tests/host.rs: No such file or directory (os error 2)`.
The include now steps up two directories. Reusing the disposable tree
also exposed `OSError: Cannot call rmtree on a symbolic link`. The staging
code unlinks an old account-origin link before creating a private copy.
Both failures occurred before running tests.

Writing two mutable buffers as `edit host,temp: Slice[u8]` makes only
the first mutable. Repeating the mode fixed the verifier error
``LSR0105 argument `scratch` of `gr_origin`: expected `MutSlice[u8]`, found `Slice[u8]```.
The continuations use numbered words because neither the borrowed names
nor the native handles can live in a shared K ABI record. The host must
pair each completion with its issuing operation. This increases the
amount of code to audit at the boundary.

The controller uses u32-sized borrowed buffers. The sheet sizes each
of two scratch slices for up to 24 times the longer input plus 64 bytes,
saturating at the ABI limit. Rust can carry strings beyond that limit.
The checks exercise ordinary sizes, malformed bytes and exact output
capacities. They do not establish parity at allocation failure or for
arbitrarily large URLs. This memory cost is outside the answer benchmark.

## First integrated result

The compiler pin was 9d7587d8, the Rust reference fa6a2bcc and the
toolchain rustc 1.100.1. The source digest in evidence.json includes
the providers. Lean approved 906 of 1,346 sites. The remaining 440
checks execute at runtime. The previous assembly of the same digest
had 905 approvals and 441 residual sites.

Regenerating the 603 vector calls produced an identical file. With
11 private probes the suite passed 614/614 on each of optimized native,
native with forced checks and sanitizers, Pilot and wasm32. All 35
named substitutions failed their selected tests. The separate kmutate
sample found zero survivors and zero timeouts in 20 attempts across
the five implementation files. This sample does not exhaust the
possible changes. Release comparisons matched Rust on a million inputs
each for sheet, answer and read.

The scratch overlay replaced the auth source directory. All 34 auth
tests passed, including the two private framework cases and two Swift
cases. The original account-origin consumer passed 9 unit, 34 lifecycle
and 3 Swift cases. The 80 passes include the normally ignored hosts.
The Swift suites include seven and fifteen deliberately changed hosts,
respectively. A second test build forced one K binding at a time to
return a wrong answer. Each of 14 bypasses failed its selected test.
That first set omitted the deadline, which had a separate K mutation.

The first coverage labels separated integration from native ownership. K
determines the security query, access class, update attributes and
status interpretation. The host translates tags to native constants,
retains and releases references, copies the data from Core Foundation
and calls the system framework. Those responsibilities are substantial
in security.rs, so that row was initially partial. Nothing in the run qualifies
storage on a physical iPhone. No shipping Rust source changed.

## Repository checks

The shared host exceeded the repository runner's 60-second limit twice.
The runner printed `Gate exceeded its 60-second budget.` and
`4 check(s) failed in 60.13s.` on Node 24.18.0. The separate commands
passed on that version. They covered seven budget categories, 22 caps
tests, issue format and 1,840 references in 36,140 files with zero
errors or unchecked references. The lane report retains the earlier
failure output.

## Moving native lifetimes into K

The preceding integrated result describes the first macOS build.
The second pass uses the host-request pattern from WORKAROUNDS item 17.
The earlier shim chose when to create and release CF objects and when to
borrow a result. The new aa_sec_step asks for each effect and controls
the lifetime of the returned creation reference. A query retains the
service and account. After the retain, K releases account then service.
A successful copy gets a length request. Only a nonempty result gets a
byte read. On failure there is no attempt to read or free a result
that the framework did not return. Change attributes, query and input
data have separate release requests in reverse order. An implicit Drop
is a fallback for a panicking hook. The generated bindings never carry
a native pointer.

To observe this in Rust, the oracle compiles the original implementation
from Owned through the end of the SecOps implementation with recording
functions in place of the Apple imports. Each operation sees zero,
positive and negative statuses. The copy also sees zero, one and three
bytes with a NUL and invalid UTF-8. The recorder checks dictionary values,
object identities and the exact copied payload. It records all creation,
call, read and release events plus ordered dictionary keys. The replay
compares those vectors to K. The separate bridge probe builds the same
recorder against the adapter. The stub object identifiers in this probe
are opaque and never dereferenced. The original Swift and framework
integration tests remain separate from this comparison.

The initial scan of the assembled replay found no duplicate top-level
names, f32 arithmetic, signed 64-bit slices or arenas. The largest
fixed array is 16,000 bytes in the unchanged grants Unicode provider.
The three nonliteral comparisons in the replay now use an explicit
length check and gr_eq. The remaining one is in the shared OAuth
provider. Its decoded keys of equal length must compare by content.
New Rust vectors distinguish a and percent-encoded b from a and
percent-encoded a. The shared file stays byte-identical. The compiler
now rejects unknown names and oversize wasm frames. No apple/auth entry
appeared in SILENT-FINDINGS or STALE-BASE. Native record imports would
still leave private transitive helpers unresolved.


## Results after moving Security lifetimes

The recording framework produced 28 traces. It observed the identical
sequences and payloads through the new adapter. The 635 Rust vectors
comprise 107 sheet requests, 5 answer cases, 495 Keychain cases and 28
Security cases. Adding 13 private probes gave 648 passes on each of the
three native/Pilot arms and in wasm32. The 45 named changes and the
44 separately sampled kmutate changes were all rejected. No sample
timed out. These are overlapping types of fault, not a claim of
exhaustive coverage. The direct comparison now includes record name
checks and app/service namespace construction. All five sets of a
million comparisons agreed. The 64-byte name limit is exercised on
both sides, including NUL, separators, multibyte input and case.

The [Security-stage raw pairs](oracle/bench-security.csv) were linked against the
same archive used for that comparison. K took longer than Rust in all
nine pairs. Both paths requested 800,000 bytes in 25,000 allocations
for a 100,000-call batch. The Rust repeat ranged from 1.31 to 148.56 ms.
The earlier conclusion about contention still applies.

The Node 24.18.0 gate timed out under load with
`5 check(s) failed in 67.52s.` All four commands passed separately.
The budget scan covered seven categories, caps tests passed 22/22,
issue format passed, and ref-check reported 299 documents and 1,978
references in 43,414 files with zero errors and zero unchecked.

That full check recorded 906 Lean approvals and 440 residual checks.
All 34 auth tests and 46 dependent tests passed, including all five
normally ignored Swift tests. The negative build caught all 17 K bindings
used by the adapter, including the deadline, flight name and new Security
step. The Security source row now satisfies the host-request rule. The
host still performs each foreign call and provides native reference
slots, byte storage and unwinding guards. The K request determines
when a live slot is consumed or transferred. At that point the ledger still claimed all three source rows.
The later audit found a limit in the sheet parser.

## First clean archive and bounds audit

I extracted the complete Laser tree at d9bd0c42a with
`git archive HEAD | tar -x -C "$checkout"`. The checker used the tools
from the environment and scratch directories outside the tree. It ran
on macOS arm64. A separate cache and target directory were empty for
`env -u RUST_TREE ./check.sh k`. The [K-only build](oracle/k-only.json)
and the full run used identical assembled K. The compiler and Lean
checker had advanced to 91ed8193. Lean approved 909 sites and retained
440 runtime checks. The Linux branch excludes the Swift hosts and
Apple framework tests and keeps the recording host. I could not run
Linux locally, so the pass counts apply to macOS only.

The slice ABI limits lengths to u32. K checks the wide sizes before
the sheet lends its inputs or the text builder adds its allowance.
Scalar probes cover the last accepted value, the next value, overflow
of the combined lengths, and u64::MAX. These checks do not allocate
multi-gigabyte inputs. Refusing a value outside the ABI can differ from
a Rust call on a larger representable string. The infallible formatter
panics if its requested size is refused. No such branch was taken in
the comparison or in the stock tests.

The regenerated calls matched all 646 vectors, including 118 sheet
cases, 5 answers, 495 Keychain cases and 28 framework traces. Together
with 16 private probes they passed 662/662 on each of native release,
native ASan/UBSan, Pilot and wasm32. The new cases exercise precedence
among invalid UTF-8, an invalid callback, URL parsing, redirect checks
and output space. Release comparisons agreed with Rust on a million
generated inputs each for sheet, answer, read, namespace and record
name. Each result class in the generator occurred at least once.

For the [new benchmark](oracle/bench-preaudit.csv) I invoked the
runner's bench example with the same static archive and reference
workspace as the generated comparison. Each 100,000-call batch
produced checksum 925,000 and requested 800,000 bytes across 25,000
allocations on both paths. K took longer in all nine pairs. The Rust
repeat ranged from 1.31 to 28.99 ms on this shared machine.

The Node 24.18.0 gate hit its 60-second budget. It reported
`5 check(s) failed in 61.69s.` All four commands passed separately.
The budget scan checked seven categories, the caps suite passed 22/22,
issue format passed and ref-check reported 310 LLP documents and
2,089 references in 47,006 files with zero errors and zero unchecked.

The archived checker passed 34 auth and 46 account-origin tests,
including five Swift tests. A second integration build bypassed each
of the 17 local ABI calls and the imported sec_name in turn. Each of
the 18 bypasses failed its selected Rust test. The private aa_fields
runs inside aa_sheet and has direct probes. The [archive inventory](oracle/archive-audit.json)
matched across all 47,964 files and links before and after the checks.
Its digest includes modification times and compares this extraction
with itself. It will vary between extractions.

The main suite rejected all 48 named changes. The initial kmutate
sample missed two changes in keychain.lsrk. Each applied the stricter
app-name rule to an ordinary name. My first probe used a lone dot,
which the grants validator rejects even for ordinary names. I checked
the seeded Rust comparison directly at iterations 225 and 1178. For
app auth.app, the lone dot yielded 26 in both calls. The name .x
yielded 20 for the namespace and 3 for the record read request.
The [focused tests](oracle/focused.lsrk) now check both cases.
The original and rerun Keychain samples selected the same eight changes.
All eight failed their tests after the correction. The sample at 8c68ae2451
rejected 44 of 44 across all five files without timeouts. The focused
suite runs separately from the full checker. Its two new assertions
use inputs already present in the full comparison. Neither sample is
exhaustive.

## Independent audit and revision

The [audit response](AUDIT-RESPONSE.md) supersedes the earlier coverage
assessment. All seven Rust files have integrated tests. The 119-line
lib.rs is partial because the sheet still expects contiguous callback,
URL and scratch buffers. Keychain and Security total 763 complete
lines. Four test files account for 1,648 replayed lines.

At integration the new secrets provider made the strict byte check
fail. The replacement is a verbatim copy, including the three extra
exports. All shared files matched at snapshot 007. The updated check
ran from a clean archive of apple/auth and its provider files. The
inventory lists its inputs and compares this extraction with itself,
including its modification times. The old 47,964-entry inventory was
for a different revision and the entire repository.

Update 7 selected compiler 3214567e and the same Lean checker as update
6. Lean approved 915 of 1,358 sites, three more than the previous
compiler on this source. Both the native library and the wasm module
also built with RUST_TREE unset. The replay and the named fault suite
each pass one file to laser test. The runner checks each version 2 entry for completion, verifies
each status and requires the exact number of passing replay cases. It requires failure
with all selected tests failed for the mutated file.

There were 671 regenerated Rust vectors and 19 private probes. The
690 cases passed separately on optimized native, native ASan/UBSan,
Pilot and wasm32. The framework supplied 28 matching traces. All
54 named faults were refused. All four updated suites rejected their
eight kmutate changes apiece under 335a4d45. The unchanged Security
suite retained its 12 rejections from 91ed8193. Each row of
[the sample](oracle/mutation-results.tsv) includes its original pin.
The counts refer to two overlapping samples.

In the five seeded million-case runs the expanded namespace grammar
produced 106,181 successes, 669,642 service refusals and 224,177 app
refusals. All results matched Rust. The direct answer comparison now
uses an exactly sized output. The additional 80 groups compare the
adapter itself with the original crate across name and UTF-8 loan
boundaries. They include the bytes used for copy requests inside
user-supplied fields. Those bytes retain their literal meaning.

The [answer measurements](oracle/bench-audit.csv) call the new adapter
on the K side. Every pair agreed on checksum 925,000. Both paths
requested 800,000 bytes in 25,000 allocations per 100,000 calls.
K took longer in all nine pairs. The repeated Rust measurement varied
from 1.31 to 78.94 ms, so these samples support no stable timing ratio.

The Node 24.18.0 combined check reported `5 check(s) failed in 61.77s.`
after hitting the repository time limit. All four commands succeeded
individually. Seven budget categories passed, the caps suite passed
22/22, issue format passed and ref-check reported 337 LLP documents
and 2,288 references in 58,246 files with no errors or unchecked items.

## Final archive run at cf931b50c5

The first full integration attempt failed account-origin's gone Swift
mutation. Its harness expected an invalidated-session exception and
received a late-send diagnostic. The unchanged host suite passed on a
fresh full run. The second checker also verifies every compiler test
entry, including deliberately failing tests. Auth passed 34/34 and
account-origin passed 46/46. All 19 bypasses failed their selected
tests, including the new aa_window bypass. The 78 files and links
in the targeted archive were unchanged.

The separate stream test passed on 335a4d45 and 3214567e. On each,
it checked 4,294,967,305 bytes in 65,537 loans. It exercises K with
reused buffers and a u64 cursor. It leaves contiguous multi-gigabyte
allocations untested. The sheet parser limit remains in coverage.csv.

The last repository gate reported `5 check(s) failed in 61.96s.`
All four checks passed separately, including 22 caps tests and
2,305 references across 60,865 files, with no errors or unchecked items.

## Update 7 follow-up on sheet input sizes

Before the edit the complete run at 3214567e passed 690 tests per
target, 54 named faults, 80 adapter boundary groups, 19 negative
binding controls and five million generated comparisons. All 34 auth
and 46 account-origin tests passed. Lean approved 915 sites with 443
remaining. Merging through 9103dc16d5 left all 12 provider files
byte-identical, including text from snapshot 007.

The 119-line lib.rs row had no host-owned lookup table, captured
visitor or mutable record to transfer. The limiting decision was a
workspace request for the entire unparsed URL before any K read.
The new K pass validates all input, tracks absolute trim offsets and
selects bytes to retain across loans. It removes tabs, CR and LF,
keeps the prefix and every redirect field, and preserves a terminating
delimiter. Without that delimiter, trimming again could remove a space
from a value before a discarded field. The key can contain up to 36
non-ignored bytes because each of the 12 ASCII bytes can be encoded as
a percent triple. The next byte rules out a match. All key decisions
and carry bytes live in K. Rust holds the borrowed memory and output
storage, converts pointers and publishes the result.

The remaining limit is joint input and scratch addressability for
oa_url, gr_origin and aa_fields. See [the reproducer](repro/wide-sheet.lsrk).
The raw length cutoff is gone. The bound on retained data and the
scratch cap in [the interface](README.md) keep the row partial.
The Rust URL serializer has its own offset limits. A successful
stream test does not establish parity for serialization overflow.
There are no floating-point parameters or build-dependent arithmetic
choices in the sheet interface.

The reduced comparison ran 10,000 inputs per generated group. The
new adapter path also checks the return and the entire output buffer
against the unmodified Rust C function. The boundary suite added 126
groups at 64 KiB, 128 KiB and 1 MiB. Each compares typed results and
two C calls, one with an invalid byte in a discarded fragment. The
[focused sweep](oracle/project-results.tsv) rejected 40 of 40 in
its first stage, with no timeout or survivor. The other five files
retain their 44 historical results. The historical hashes in the
[manifest](oracle/samples.json) were reconstructed from the named
source revisions and checked against the recorded mutation lines.

The first archive run passed 697 cases per target but failed the
negative suite. Only 61 of 62 faults were rejected. With phase 4
replaced by phase 1 after a fragment marker, the old example starting
with `#?redirect_uri=x` still ignored the field because its name started
with a question mark. Two additional inputs start the fragment with
`redirect_uri=x` directly, with and without a preceding query. A focused
replay of that exact mutant failed test_aa_project_fragment and passed
the other six tests. The changed vectors required a second project-only
sweep. Both sweeps use the same seed and only one set counts.

A separate release stress run projected 4,294,967,362 URL bytes to 49
and returned the 18-byte scheme com.exact.notebook. It validated
4,294,967,305 payload bytes across 65,537 loans through the read, app
namespace and answer operations as well. This reuses storage. It is a
K state and offset check without a contiguous Rust oracle of that size.

## Final sheet projection check

The clean targeted archive from Git tree
`03843985bb587a02c5e6d62f25d98862b3df6584` passed on macOS arm64.
All 84 entries retained their modes, sizes, timestamps and contents.
The before and after inventory digest was
`3824097f86f25b14a03770fc9051bdb107002d771a01d01379fe92f504ef984c`.
The earlier archive-audit.json describes the earlier audit. The
[full evidence](evidence.json) and [standalone build](oracle/k-only.json)
have the same assembled K digest. On 3214567e Lean approved 933 of
1,401 sites and retained 468 runtime checks.

* All 671 vectors regenerated byte for byte. With 26 private probes,
  697 tests passed on each of optimized native, ASan/UBSan, Pilot and
  wasm32. All 28 Security traces matched.
* All 62 named faults were rejected. The refreshed project sweep
  rejected all 40 in the fast stage, with no timeout or survivor.
* Five million generated inputs matched, including one million sheet
  comparisons through both the direct K function and the C adapter.
  All 206 boundary groups passed.
* All 34 auth and 46 account-origin tests passed, including the five
  Swift host tests. The checker found 21 bindings. The stock tests
  passed, and the check detected all 21 skipped calls and all 21
  replaced returns. It compares failures by test name with stock
  on a suite failure. No stock exception was needed in this run.
* The Node 24 repository gate exceeded its 60-second budget. Its four
  parts passed separately, including all 22 caps tests and 2,475
  references with zero errors or unchecked entries.

No coverage row rose. The limit in lib.rs remains. Linux and physical
iOS were unavailable. The previous answer benchmark still describes
the unchanged answer path. No sheet speed improvement is claimed.
