# Studio port study

## Ownership

[observed] The pin has one library file. The board's design is named by
the session digest. An entry generation also changes on selection and
input without a revision change. A running worker still owns its credit
after a newer generation makes it ineligible to publish. The two private
states in board.lsrk and worker.lsrk retain scalar indices across the
host calls. schedule.lsrk checks the completion before touching a
preview. The test-only seeded faults go through the same transitions.
The launcher, session, compiler and static emitter remain separate crates.

[inferred] A stable ordinal works in place of a completion's name lookup
because declarations are unique, append-only and never reordered. No
consumer is allowed to forge job identities. No deduplication defense
against a malicious channel is claimed. A board can lend at most the
u32 slice length in words. The Rust usize collection model permits
larger arrays on a 64-bit machine. Physical allocation failure, panicking
callbacks and a disconnected worker that never sends Done are untested.

## Dependencies and friction

[observed] The vendored K files come from base snapshot 007, Engine API,
Studio API, Model, Session Host and the shared Contract CLI declaration. The
build uses the host's manifest reader, digest, comparison, UTF-8 writer,
decimal writer and engine verdict and failure declarations. The adapter
speaks typed Studio values so it never needs to parse or emit their JSON.
Earlier API and base snapshots disagreed on the base_string signature.
The current copies agree. Joining reachable definitions keeps the host
and Studio declarations unchanged and excludes the unused codec.
Update 7 still excludes bool fields from cross-file row slices.
The generated Rust slot
constants come from the same K declarations used by the state machines.

[observed] The Contract lane still lists forma_params.rs as untouched.
The local studio_contract in dependency.lsrk supplies the publication
decision, including the zero-live and all-refused cases. The driver
invokes the real Contract dependency for compilation, validation, file
installation and rollback. Its callback runs the K edit continuation.
The Contract CLI remains an external dependency.
A launcher query or launch likewise invokes the user's registered Hosts.
K has no open trait callback ABI. These operations require a carrier.
Only the dependency snapshot's reachable definitions enter the generated
unit. No type definition was forked.

[inferred] Keeping the first failure and the slot generation visible
made the retry and cleanup paths straightforward to test. Most adapter
volume comes from the variants Rust requires when lending a typed
record and reconstructing a returned value. The protocol is private
because a bare integer would otherwise authorize an unchecked transition.
A payload-bearing request enum would reduce the number of manually
paired tags and fields. No new language feature is needed for correctness
within the measured interface.

## Evidence design

[observed] The scripted clients compile against both libraries. They
compare complete public results and ordered records, including host
closure. The sample contains the test scenarios and mock, bounded
selections, declaration failures, edit failures, malformed host replies,
fixture exhaustion, and a deterministic sequence from seed 0xe323.
Each scripted ABI observation is retained only after comparing the
client outputs. The portable replay checks every word before and after
one transition. Its private intermediate states are observations of K.
The independent Rust oracle is the public result and effect sequence.
A K trace alone could preserve an incorrect private representation.

The original board tests also run through a forwarding observer over
both builds. The runner compares the synchronous answers including
ordered cards and error text. A tick can see a different completion
order on the same host. Reads can show different intermediate refresh
states. The original tests validate those races and the K suite replays
the actual observed completions. The static-web tests are registered
by studio/server. They do not call Studio. A separate copy of the
fixture expressions records anchor matches, refusal terms, normalized
source comparisons and size checks. The emitter, Brotli and the test
fixtures remain Rust or Bun. None counts as library work.

## Negative controls

[observed] The first kmutate sweep used seed 1 and a limit of 12
faults per file. All 10 candidates on select and all 5 on dependency
were sampled. The other four files are samples. Of 63 faults, the
first offline script replay rejected 62. Disabling the test-only
EagerDeclare branch survived because none of the public clients can
set Fault. A new private continuation at declaration step 13 now
requires the early launch and propagates launch refusal. It rejected
that mutant at test 112. The private checks also cover the other four
fault settings. This sampling leaves many individual edits untried.

[observed] The original web test with desktop Chrome timed out on
Target.createBrowserContext at the first launch by hand. Eight other
Rust tests passed. The launcher now looks for the installed Chromium
headless shell in the Playwright cache before falling back to desktop
Chrome on macOS. CHROME overrides discovery. The timeout stays at 15 s.

[observed] The installed Chromium shell passed the isolated web test
and the next full stock run's web case. That run failed six engine
launches before reaching the board. A session first binds an additional
socket whose name includes the PID and a nanosecond timestamp. Its
88-byte prefix grew to 104 bytes with a five-digit PID, one byte too
long on Darwin. The runner uses a short test scratch root to leave
space for the suffix. All eight non-web cases passed on this path
against both the original and the replacement. A later stock invocation
again hit the browser timeout. The measurements include machine load.

## Results before the portability audit

[observed] The source pin is fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
Compiler 2f0700f0 built the native static library without the reference
tree. Lean approved 525 of 909 sites. The remaining 384 keep run-time
checks. Optimized native, sanitizer and Pilot passed 123 tests apiece.
Release Wasm passed those same 123 and a separate 54-step lifecycle.
The typed mock comparison included 145 public operations in 26 scripts,
matching every answer and effect, including repeated fixture selection
and the 63/64 response boundary. This yielded 1,402 distinct private
transitions. We also compared one million deterministic manifest
projections against serde_json, including malformed inputs. There were
568,979 selected paths and no observed differences. This exercises a
dependency boundary. It does not establish full JSON compatibility.

[observed] Skipping each of new, call, the worker and drop was detected.
All 26 implementation faults and four canvas predicate mutations were
rejected. The file oracle/initial-kmutate.tsv records the first sweep
including its miss. These results concern the implementation and the
observed protocols. Host allocation failure, another operating system,
the full Contract compiler, byte loans beyond u32 and hostile sequences
of raw ABI calls remain outside the experiment.

[observed] The successful original web and non-web executions together
recorded 98 board calls in nine cases. The corresponding K executions
had the same counts, and all 49 synchronous calls agreed including
order and diagnostics. Each side used the original tests for the
remaining 49 Tick and Read results. Two runs with the same public
effects can still have different numbers of ticks. The saved transcript
is one schedule. The integrated archive combines the original K run,
including its failed engine launches, with the successful short-path
engine rerun and seven calls from the server. Its 1,034 distinct steps
passed in 65 tests on each of the three K arms. The dependent server
passed its five tests. Its seven separate canvas tests passed with
zero Board calls. The archive is useful for catching changes to internal
words, including pending jobs which cannot be read through the API.

[observed] The first combined stock and K commands each reported
three passes and six failures at the same socket path limit. The
web and race cases passed in both. The first snapshot recorded
the initial failures and the successful test executions separately.
The subsequent checks use the shorter root. Running the full command
in a fresh checkout generates new evidence in the target directory.
The first snapshot also recorded the independent kmutate sweep and
the separate benchmark. This is an experimental replacement for this
crate alone. Leave the shipping Rust workspace unchanged.

## Initial live-bound cost

[observed] Both implementations were compiled into the same optimized
benchmark client. It links the release K library and shares Cargo's
unoptimized dependency graph. Fixture creation and two live launches
precede the timer. Each iteration constructs a selection, crosses the
public interface and checks the complete refusal. For ten alternating
pairs of 20,000 calls, the medians were 6.87 microseconds per Rust
call and 12.09 per K call. The median paired K/Rust ratio was 2.26.
The second Rust control took 6.33 microseconds per call at the median.
The process high-water mark was 4,160 KiB for the two implementations
together. The initial samples are in oracle/initial-bench.csv.

[inferred] The loaded host limits the comparison. Even the second Rust
run divided by the first ranged from 0.49 to 2.82. The K implementation
makes several ABI calls to search three entries and construct the error,
and the driver allocates its strings. This test cannot isolate the cost
of each call, apportion resident memory or predict the cost of a web
refresh. It is enough to identify a slower measured path.

## Initial integration reruns

[observed] On the shorter path, a single unfiltered call to the
adapter's test executable passed all nine board tests in 796.91 s.
It made 2,735 logged K calls. Including the server's seven calls,
the 1,034 distinct transitions were byte-identical to the saved
archive. The fresh replay again passed 65 tests per K arm. The 65
archived tests also passed on Wasm, bringing each target to 188
saved checks. A second kmutate sweep of the same 12 board faults
rejected all 12. The baseline 63 now have no unresolved survivor.

That snapshot combined commands from the failed long-path run and
successful reruns. The stock binary passed its browser case and
the other eight in two invocations. The pinned tests were unchanged.
No clean end-to-end invocation of the last runner revision was timed.
The archive and short-path checks were verified separately. The
repository gate exceeded its 60-second budget under contention.
All four components passed independently after the second merge.

## Portability audit on Update 5

[observed] The six base files match the published 006 snapshot byte
for byte. The runner checks the latest published snapshot as well as
the saved hashes. A standalone mutation copy can use the digests
alone. Stock Rust and the replacement both take the original board,
canvas and server test sources from the specified tree. The only
test path override recognizes the two fixture name prefixes. The
client obtains expected OS messages from Session Host on the same
machine. No absolute scratch paths enter the committed cases.

[observed] Limits are tested at the maximum and one past it. A row
count that cannot fit the loan fails before any slot is installed.
An overlarge fixture comparison closes a newly acquired host while
leaving a borrowed one live. Additional clients check design versus
source I/O failures, duplicate names competing with absent launchers,
and unknown versus capacity at a zero live bound. The size checks
exercise the arithmetic and continuations without allocating the full
buffers. The adapter retains opaque Rust values and invokes the OS,
user callbacks and the external Contract transaction on K requests.
There is no serde derive in the replacement. The library has no
floating-point operation or platform math dependency.

[observed] The default seed-1 sample rejected 175 of 175 faults with
no timeouts. It exhausted select (10) and dependency (5) and tried 40
each in board, schedule, worker and text. The first board and schedule
runs spanned a compiler change and were repeated in the Git archive.
The other four used a detached copy with the same implementation,
joiner, order and replay vectors. The final Update 5 sweep repeated all six in the
Git archive. Every sampled change and disposition matched the previous
sweep. The command runs the joined program in the mutated copy. [The final rows](oracle/kmutate.tsv) record the
actual changes. The original 12-per-file sample and its retest remain
separate historical data. Undetected faults outside the sample remain
possible.

## Archived run on Update 5

[observed] I extracted `git archive HEAD` at 6d8ef4959 into scratch
and ran the unedited check there with LANE and LANE_ROOT unset.
The before and after inventories of 92 paths under Studio agreed on
SHA-256 and file modes. The source archive was new. The Cargo target
and Laser cache were reused. The K build also ran with RUST_TREE
unset and a separate target. The host was macOS-27.2.1-arm64-arm-64bit.
The full run used rustc 1.100.1 (20ddd0171 2026-11-25) and K 91ed8193.
Lean approved 560 of 927 sites. The other 367 retain run-time checks.

[observed] All 145 operations in 26 scripts matched Rust along
with their ordered effects. The scripts exercised all seven Board
operations and shutdown. All 7 bypasses were detected. The manifest
generator matched Rust on 1,000,000 projections with 569,059 selected
paths. Of 1,000,000 generated revision inputs, 265,685 were canonical.
All results agreed. The revision oracle checks lowercase spelling
and the Rust radix parser. These samples do not cover arbitrary JSON
documents or every size of input.

[observed] Each of optimized native, sanitizer, Pilot and release Wasm
passed 128 scripted and private checks plus 65 saved integration checks.
Wasm also exercised a 54-step lifecycle. The seeded checks rejected
34 implementation edits and 4 canvas edits. Both builds passed all
9 board tests without a filter. Rust recorded 98 operations and the
adapter recorded 98. The 49 synchronous calls agreed byte for byte.
The adapter made 2,735 logged calls. The server passed 5 tests
with 7 logged calls. Its 7 canvas tests made none. The combined
trace supplied 1,034 distinct transitions to 65 fresh tests per
Laser arm. The Update 7 results below supersede that evidence.

[observed] Two earlier archive attempts on the previous compiler
failed with a 15-second browser context timeout. The first affected
the adapter. The second affected both builds. A standalone probe
also hit the timeout without any Studio code. Neither the timeout
nor the assertions changed. The browser remains a load-sensitive
prerequisite. I did not run a Linux host.

[observed] The Update 5 [live-bound benchmark](oracle/bench.csv) measured
7.99 microseconds per Rust call, 17.23 per K call and 8.31 for the second
Rust control at the median. The median paired K/Rust ratio was
2.02. The second Rust timing divided by the first ranged from
0.34 to 1.54. The shared process peaked at 4,064 KiB.


## Independent audit on Update 7

[observed] Before changing the vectors I reproduced m7 on an archive
with the earlier fixtures. The scenario and the host were identical in
its sole NoHost example. Reversing the roles of two unequal strings in
two new calls to the pinned board makes each field observable. The
replay failed with m7 and passed with the unchanged implementation.
The message and fix are both checked. At that revision Rust Debug rendered Record, Answered and Verdict.

[observed] All 18 dependency files match the integration sources.
The final merge added Engine API records that the join does not use.
After copying the new definitions I verified that the joined bytes
still matched the archive build exactly. The runner compares the six base files with the
newest publication (007 here) and a frozen SHA-256 index. Requiring a
specific snapshot number in addition to the byte comparisons caused
the reviewer's clean check to fail on an identical publication.

[observed] The newly inventoried server is a separate package.
The integration branch added its own server/coverage.csv after this
lane's initial F3 entry. Under R6 that table owns the only row. The
following observations apply only to the supplemental server.lsrk
comparison here.
The comparison links the original private helpers beside the exported
K functions. The length parser distinguishes a syntax error in a long
field, u64 overflow and a representable number over 4 MiB. The last
two give different 413 bodies. The percent decoder accepts a plus sign
in the first hex position as the original Rust radix parser does.
It applies replacement spans after decoding. The generated comparison
uses deterministic fragments, decimal fields, randomized ports, escapes,
Unicode and 8 KiB fields. It compares all nine helpers on a million inputs.
The saved cases use the original Rust outputs and all 256 header bytes.

[observed] The K-backed copy of the server passed the five original
tests and recorded eight distinct helper calls. None of the five passes
a path parameter to decode. The fixed and generated comparisons cover
that function, including malformed encodings. Bypassing each helper
separately broke the comparison. The public binary still depends on Rust
for request and authorization logic, CLI, I/O, JSON, routing, scheduler
and file service. In particular the Studio API port does not yet expose
the exact serde_json text needed in HTTP errors.

[observed] All 40 sampled server mutations and all 40 text mutations
were rejected on 3214567e. The 135 rows from unchanged files retain
the recorded pin 91ed8193. No sampled fault survived or timed out.
The per-file digests and commands are in oracle/kmutate-pins.tsv.
These samples cannot rule out faults at untested sites.

## Audit archive run

[observed] The unedited full check passed in a Git archive of
13cabbd899 on macOS-27.2.1-arm64-arm-64bit using rustc 1.100.1 (20ddd0171 2026-11-25)
and K 3214567e49a7c269f30b969994aa3e2fde1541a2. All 110 archived file
hashes were unchanged. The archive reused private Cargo and Laser
caches. A separate build without RUST_TREE produced the same K source
digest. Lean approved 621 of 971 sites and retained 350 run-time checks.

[observed] The board matched all 145 operations in 26 scripts. Both
board builds passed 9 tests. The 49 synchronous calls matched byte for
byte. The unchanged dependent passed 5 tests and canvas passed 7.
The separate server helper build also passed 5. The original board
and dependent tests recorded 2,740 returned K calls. Their 1,039
distinct transitions supplied 65 fresh checks per Laser arm.
The saved suite and archive passed 223 and 65 tests respectively
on optimized native, sanitizer, Pilot and WebAssembly.

[observed] The million generated manifests, million revision keys
and million server inputs matched Rust. Each of the seven board and
nine server bypasses changed the comparison. The ordinary check
refused 47 implementation mutations and four canvas edits.

[observed] The first clean attempt hit a connection reset during the
original server's request-limit test and a browser context timeout
during the web test. The unfiltered server retry passed. Browser retries
also encountered a context timeout in the test's direct Rust launch
and a shutdown error. The successful integration retry and full run
used Playwright Chromium headless shell 1255 through the optional
launcher documented in README.md. The original helper, assertions and
deadlines remained unchanged. Linux was not run.

## Moving host decisions into K on Update 7

[observed] The three assigned rows already covered 2,146 lines. This
pass changed the implementation of studio/src/lib.rs without raising
any row. Studio API and the development server have separate tables.
The supplemental server comparisons award no additional lines.

[observed] The model's verdict order matches all 22 standalone labels
used by Rust Debug. The board now delegates the transfer of a newly
launched copy and consumption of input to studio_publication. A borrowed
preview does neither. A named K function parameter cannot represent an
open set of Rust Host implementations stored across calls. The opaque
handles, external payloads and host-provided Debug for Record and
Answered stay with the host. The board has no floating-point parameter.

[observed] The comparison protocol now requests up to 16 MiB at a time.
The oracle compares equal buffers and buffers differing at the first
byte of the second window. It also compares 771 pairs of prefixes,
suffixes and empty strings. For every split of bytes 0 through 255,
seven chunk widths give 1,799 digest checks against revision_of.
The 38 message and fix comparisons use UTF-8 and three control bytes.
These compare the two K transports. Stock Rust supplies the independent
script transcript. The template reader never scans a borrowed field.

[inferred] Physical allocations above 4 GiB remain untested. A u64
offset and a small borrowed slice suffice to finish a large comparison
or hash. The imported manifest parser needs random access to a single
input. Its u32 limit and the private board word count remain distinct
from the chunked fields. A larger parser would need a segmented input
protocol shared with Session Host.

[observed] The new carrier file has 107 possible mutations. Of 40
sampled with two jobs, the cheap replay rejected 39. At equality,
returning 16,777,216 directly and returning the remaining byte count
give identical answers. The broader replay also accepted this change.
No sample timed out. The earlier seven samples retain their input sets
and pins. The runner checks the source digests and the recorded counts
on every full run. Only the carrier sample used the current joined unit.

## Full check after the ownership changes

[observed] Before the edits the stock web test failed at board.rs:135
because Chrome 68502 did not exit. The other eight stock tests and
all nine K-backed cases passed. The final unfiltered check passed
both suites using the same Chromium headless shell 1255 launcher and
unchanged deadlines. The stock and K failure lists were empty.

[observed] On macOS arm64 with rustc 1.100.1 and K 3214567e, Lean
approved 635 of 989 sites with 354 checks retained. The standalone
build without RUST_TREE used identical K bytes. All 19 vendor sources
matched the integration tree at 31a620780c, including the Session
Host copy of diag/sha.lsrk and the six files from base 007.

[observed] Both transports matched the stock transcript of 145
operations across 26 scripts. The scripted trace contained 1,402
distinct transitions. A million manifests selected 569,059 paths.
Of a million revision keys, 265,685 were canonical. All matched Rust.
The private server comparison matched 91 fixed and a million generated
inputs. All 20 skipped entries and all 20 substitutions were detected.
The runner rejected all 47 manual K faults and four canvas faults.

[observed] The original dependent and the server helper replacement
passed five tests each and canvas passed seven. Each board recorded
98 operations. All 49 synchronous operations matched. Board and
dependent tests produced 2,742 observed calls and 1,034 distinct
transitions. Each Laser arm passed 65 fresh checks. Each also passed
253 saved suite checks and 65 archive checks, as did WebAssembly.
The earlier timing sample was not repeated for these changes.
