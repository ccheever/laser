# Carrier study

The wake transition takes flags and the state of the queue while locked.
The test enumerates the private Rust methods over all flag combinations,
including the four callback actions exercised by carried_tests.rs. The
oracle compiles those methods verbatim with opaque stand-ins for external
types. It cannot detect a host that invokes a callback before unlocking.
The integrated reentrancy test checks that property.

The paired workload begins a notified pump and arms with every third
turn ready. It includes callback clone and invocation on each post and
excludes the lock. The flag word omits the callback and queue storage.
The Rust Wake size includes the two map headers. These sizes describe
representation, and give no estimate of total heap savings.

The private channel trace uses the Rust implementation from CarrierStarts
through retire. It substitutes an inert process with controllable spawn
failure and exit status. The trace fixes callback order independently
of scheduling. Sixteen streams include duplicate keys, the two highest
ticket bits, old generations, cancelled queued answers, process loss,
and eight seeded sequences. The K replay compares sent and queued counts,
serial, generation, terminal state, action and ordered capabilities after
each event. It uses the cell key as capability for this test. Check real
typed payloads separately at the adapter.

The index adapts the descending bit tests in directory.lsrk to one u64
and the queue takes the double links of layout_graph.lsrk. Branch, leaf
and notice use the same four-word free list. The queue can unlink a
cancelled answer in constant time after lookup. The slot left by a
dequeued answer stays reserved until the actor consumes the answer.
The K backing allocation remains at its high water mark until released.

The startup overlay requests the carrier build and maps link masks, file
observations, engine selection and failure text. The adapter retains the
app path, compiler and worker objects and invokes the Exact3 services.
The UTF-8 validator is the unchanged base 006 text.lsrk. An import keeps
its implementation separate. The message differential generates one
million input triples, including invalid UTF-8 and embedded zeroes. It
compares against Rust string formatting, with literal diagnostics for
the fixed messages. This is weaker than running each actual failed
startup. The full suite also runs the exported K tests on wasm32.

The first isolated pipe run failed at carried_tests.rs line 280 in
stock Rust. The paired rerun in oracle/pipe-initial.txt shows the same
deadline in each arm. Both use the upstream process reader and writer,
unchanged carried_tests.rs and a projected engine type for the ticket
and capability. Six channel cases and one engine input case passed in
each arm. This limited harness does not count as an integrated run.

The 40-edit wake, index and startup samples initially refused 38, 35
and 37 edits respectively. See oracle/km for all edits, including the
survivors. Four return-value or bit-mask edits preserve behavior as
explained in mutation-survivors.tsv. The remaining six exposed missing
tests for cancellation after dequeue, module processing, exact and short
message loans, and the unwrapped failure text. The directed seeds include
each surviving behavior change. The startup test now writes into a fresh
exact loan after measuring with no space. These sweeps predate the
additional launch sequencing and ownership query.

Launch now advances through a four-word request projection. Only the
matching serial, epoch and session advance it. A failed effect consumes
its serial and prevents readiness. The host transfers the compiled
engine and channel on the final request, or drops local handles when a
launch fails. Module startup, inline worker construction and the factory
callback are synchronous. A per-invocation local handle table supplies
their identities. The process reader retains the channel generation
across callbacks.

The module-only entry must link no writer symbols. The host supplies
optional function pointers at the three distinct constructor sites.
Combining those sites and naming the writer in a common function would
make it reachable even when K chose an empty link mask. This matters to
the symbol assertion in engine/js-carrier/tests/module_only.rs.

The second wake run (compiler 91ed8193, oracle/timing.txt) gave median
times of 29,173,209 ns for Rust and 136,488,958 ns for K per 500,000
pairs. Host load varied during the run. The Rust record occupied 88
bytes and the K flag word four. The K mailbox additionally needs a
128-byte header, 32 bytes per index or queue cell, unused capacity
and host payload storage. No whole-channel memory advantage was measured.

On the same pin the first isolated control passed all eight cases and
the linked run passed seven. In another four runs with output enabled,
both controls and both linked runs missed the repeated-answer deadline.
See oracle/pipe-repeat.txt. The deadline is part of the correctness
check. These observations neither establish parity nor isolate the
cost of K in a concurrent process.

The published record layouts import directly from types.lsrk on both
targets. The private bit index uses no other package. The startup
descriptor projects opaque application callbacks to local IDs. Engine
API capabilities, compiled plans, compiler objects, engine replies
and process transports stay with their respective Exact3 owners.
The isolated Rust projections are harness fixtures only.

The two captured_calls_tests.rs tests drive State and replay journals
without a CarrierChannel. Several calls_tests.rs cases also inject
answers directly, including the seeded Caltrain journal cases.
Those inputs need the resident group's implementation to count as K
replays. Three CLI cases construct support::Scratch directories at
absolute /tmp paths. TMPDIR cannot redirect those directories. The
on-lane Darwin runner applies the same file and network restrictions
to both builds and preserves the resulting failures.

A clean invocation of ./check.sh pipe on 91ed8193 also ended with seven
passes and the repeated-answer deadline in each build (17.47 s and
11.65 s for all eight tests respectively). See oracle/pipe-command.txt.

After adding the launch sequencing, repeat the sweeps from this
directory with SES_STARTUP set to the absolute path of ../types.lsrk.
For each implementation file use `kmutate FILE.lsrk --root . --run
'python3 oracle/mutate.py' --out OUTPUT.tsv`. Set TMPDIR to private
scratch. The check builds the modified implementation with Lean for
wasm32 and executes the full vector suite with Node. Records ending
in -91ed8193.tsv contain the second sample. Startup refused 40 of 40,
wake and channel each refused 38 of 40, and none timed out. The four
survivors in mutation-survivors.tsv remain equivalent. Forced native
binding returns and the 14 directed source edits are separate checks.

Compiler update 6 prompted a second look at the Rust payloads. The
resident channel passes public metadata, while an engine capability
itself is private. The metadata is a SesCapability and can be stored
losslessly in K. Hostless calls project their epoch and journal ticket
to the same storage. Neither ticket need equal the transport key.
The projection follows the four session kind ordinals. The engine
retains authority. No new engine capability can be minted from the row.

The loan now holds the source and metadata for each live ticket.
Two header cells and ceil(source bytes / 24) continuation cells share
the channel free list. K allocates the whole chain before publishing
it and rolls it back on shortage. A short read never consumes a row.
The consumer extracts it under the mailbox lock before reusing the
removed leaf. This removes the Rust capability vector and its source
clone. Incoming Heard objects, including engine-owned reply data, are
still host values. They stay in the host pool only for the lifetime of
their K notice. The platform callbacks capture state and can be invoked
later by other threads. The new same-module function parameters cannot
represent those captures. No duplicate shared declaration is needed.

On 335a4d45 the isolated stock and linked executables both passed all
eight tests, including the real repeated-answer deadline. The totals
were 24.50 s and 19.84 s respectively. See oracle/pipe-335a4d45.txt.
Earlier timed-out runs remain relevant. Neither the tests nor the
deadline changed. The wake pair medians on this pin were 28,682,542 ns
for Rust and 75,842,625 ns for K. The raw samples in
oracle/timing-335a4d45.txt show how sensitive this is to machine load.

On 335a4d45 the channel sweep initially refused 34 of 40 changes.
Five survivors weakened or narrowed slot checks. The expanded saved
row case covers invalid and truncated slots, a leaf in the final
four words and a short projection. Rerunning the same 40 edits refused
39. The ignored return in ses_c_free remains equivalent. The wake
sample still has only the two equivalent OR changes. The older ignored
return in ses_c_replace is now on line 71.

The 335a4d45 startup sweep refused all 40 edits. In the final three
samples 117 of 120 edits were refused with no timeouts. All 16 directed
source edits and all 23 skipped binding calls were refused. The full
portable rerun with the new slot boundaries again passed 25 cases per
arm. Lean approved 148 of 289 sites on each target. The other 141 sites
retain their checks.

The first Darwin sandbox profile denied writes to the lane itself.
The resulting stock report in oracle/guard-failure.json is invalid
for comparison. The replacement grants the lane and /dev/null, and
the runner verified a private directory and Unix-domain socket there.
A later stock JS attempt stopped in an account fixture. Its cleanup
connects to its own listener before joining the worker. Denying an IP
connect but permitting its bind left that worker waiting for a wake.
The final lane guard denies both operations, so the fixture reports
the restriction during setup. The suites keep the upstream assertions.
The separate host-engine run exercises another actual session dependent.

## Shared carrier requests

The lead marked Carried.sent adopted at 549c1a092f. The store uses
SesCapability directly and preserves independent transport and journal
keys. A second generated comparison now round-trips the saved row,
tests short output before consumption and rejects a second transfer
for each valid source. Invalid UTF-8 must leave no saved row.

The launch actor issues a command while holding the mailbox lock,
drops the lock for the host call and accepts the matching completion
before updating the channel. A failed spawn consumes the epoch. A build
failure retains the diagnostic slot and cannot issue a command. The
factory trace compares the original Rust methods and adapter against
the same synchronous process effects. The eight observations include a
second ask after a build failure and a fresh start after retirement.

The first factory sweep found that the adapter observed only the
request opcode. Three changed identity fields went unnoticed. The
native interface now returns SesRequest and the tests inspect the
whole descriptor. Rust still converts a boxed Starts into the channel's
registered slot. The existing Rust signature carries no tag identifying
the closure that created it. A K-to-K handoff retains that tag.
See NOTES.md for the remaining callbacks and shared observer.

In oracle/pipe-factory.txt the unchanged five-second repeated-answer
guard failed on both isolated runs. Each passed seven other tests.
The direct comparison includes a process input test together with the
seven tests in carried_tests.rs. These executions use projected payloads.

With 3214567e the factory sweep rejected 43 of all 44 mutations
without timeouts. See oracle/km/factory-3214567e.tsv. Reproduce with
SES_STARTUP set to the absolute path of ../types.lsrk and
`kmutate factory.lsrk --root . --run 'python3 oracle/mutate.py' --max 100`.
At line 13 a built request can fall through to the general constructor.
Its application has already been recorded and its operation handle
is zero, so all seven request fields agree. See mutation-survivors.tsv.
The initial sweep crossed a live compiler replacement and is retained
as diagnostic output only. The other implementation files are unchanged.
The lead's combined.assemble produced the same module as the group
build after stripping blank lines and comments.

The 3214567e isolated comparison initially passed eight stock cases
and seven linked ones. Running only the repeated-answer case twice
per build, linked first then stock first, passed both controls and
one linked run. In the upstream test seed, Wake::admit returns before
looking up any answer ticket. The previous adapter still ran the
ordinary path first. That changed the first ticket's slot even under
the seed. After dispatching the seeded admission first, the unchanged
full isolated suite passed 8/8 on each side. This includes the fault
that must observe 20,000 answers and 20,001 turns. See oracle/pipe-3214567e.txt,
oracle/pipe-repeat-3214567e.txt and oracle/pipe-order-3214567e.txt.
The successful pair cannot establish that the ordering caused the
earlier deadline misses.

The new wake baseline in oracle/timing-3214567e.txt reports medians
of 73,434,250 ns for Rust and 104,704,875 ns for K. The seven pairs
are highly variable. The 88-byte Rust Wake includes the queue headers
and callback. The 4-byte K flags exclude those resources. The two
numbers cannot establish an allocation advantage. Keep shipping Rust.

The first directed completion mutation skipped the only reference to
ses_launch_finish. Update 7 reported LSR0202, unused import, with zero
executed tests. The check rejected that evidence. The replacement
skips completion on a failed spawn only. It compiled and both the
original Rust trace 1 and the epoch case rejected it in every arm.

## Shared startup, module and observer operations

The five shared providers import unchanged. The Rust selection API
returns a function pointer before a plan or verifier exists. Two host
entry points forward the selected tag at invocation, when K can consume
the operation with the verifier. The ordinary and collection paths use
the same selection. The inline worker launches with the original plan
and its subsequent factory receives an empty plan.

A callback may enqueue a reply before returning. Submission borrows
the saved leaf under the lock and carries a SesAsked through the host
call after unlocking. Queue admission still rejects repeated answers.
A separate SesNotice binds an opaque Heard to each admitted cell.
Cancellation and dequeue take it before reuse. Retire invalidates the
whole loan. Each counting observer shares one mutex-protected K cell.
The host supplies the target width. The portable replay tests both
widths and the private channel count remains independent.

The stock module trace exercises synchronous answers, duplicates,
factory refusal, module closure and shared counts across three channels.
All 43 generated calls failed the omission check. The first replacement
sweep accepted a zero cancel result because the pending count was
already decremented. A queued reply now exposes the lost release.
All 43 answer replacements then failed. See oracle/adapter/probe.py.

### Shared provider evidence

In addition to the factory and module traces, oracle/startup.rs
runs the actual Rust selector and startup function against projected
host operations. It records the effect order through mapping, a worker
refusal, launch with and without app sources and missing links. The
stock and linked traces matched for all 44 combined events. The first
test driver compiled the new scenario but omitted its stock call and
failed the trace equality check. Both drivers now invoke it.

The startup sweep in oracle/km/startup-3214567e.tsv rejected 40/40
samples with no timeout. Only startup.lsrk changed. The directed check
places each mutated function and its affected callers under distinct
names in a single test file. The original compact tests also run in
that file and must pass. Every fault must have its own runtime failure.
Compiler rejection and exhaustion earn no credit.

The isolated pipe run in oracle/pipe-shared.txt missed the five-second
deadline in both executables. Each passed seven other cases. Keep the
timing miss visible. A matching failure set in the full comparison
also leaves the integrated flag false.

### Portable results for the five imports

The clean replay on 3214567e certified 158 sites and retained 144
runtime checks on each target. All 31 tests passed on optimized native,
sanitized native, Pilot and Wasm. Each million-input comparison accepted
534,673 inputs and rejected 465,327. All 29 directed mutations failed one
or more runtime tests. The batch had 109 expected failures and 115
passes. The unmodified compact controls all passed. The raw sweep is
separate from these seeds. The binding probes substitute a default
return before or after executing each generated call. They establish
sensitivity to those faults. An adapter computing the correct result
independently would require a separate provenance check.

The static library measured 148,680 bytes and the Wasm module 133,276.
For 500,000 rearm pairs the median of seven samples was 19.27 ms in Rust
and 125.58 ms in K. See oracle/timing-shared.txt. This measures the wake
operation only, including the K boundary. The 4-byte flags exclude the
host and queue. The Rust Wake is 88 bytes. The machine was heavily loaded,
the variance was large and these results cannot establish parity.

The supplemental ./check.sh pipe-opt run kept debug assertions and
overflow checks on both sides. All seven unchanged carrier cases and
one process input test passed in the linked binary. Stock again missed
the repeated-answer guard. The command returned 1. See
oracle/pipe-shared-opt.txt. The full set of carrier test inputs ran
through K, including both pending sizes and the seeded admissions.
This supports replay at rung 1. The different deadline results do not
establish differential or integrated success.

### Reproducing the controls

oracle/km/startup.inputs.json records SHA-256 digests of the startup
sample, all assembled sources, providers, vectors and their readers.
The receipt also binds the directed test program, its generator and
the edit list. The second portable run refused a stale pin in preflight
and a changed directed program missed the cache. The verified replay
repeated all portable tests, vector comparisons, generated inputs and
adapter controls. It agreed with the uncached run. No samples from a
different compiler count toward these results.

The integration check now continues through both Caltrain targets
even when the library target fails. The stock Cargo run stopped at
the library target. Running its unmodified calls_cli binary separately
with --ignored caltrain_ under the same lane guard failed at
session/tests/support/mod.rs:42 with Operation not permitted. The
fixture unconditionally writes to /tmp. The hourly invocation failed
at the same line.

### Session integration

The portable replay and Cargo comparison ran as separate phases in
private target directories. The Cargo phase used the same assembled
carrier module with the unmatched-answer test hook. Only the linked
workspace replaced carried.rs. The harness checked test digests in
both trees. The two public examples agreed on 19 observations. Both
CLI builds succeeded.

| Unfiltered parent tests | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-session stock | 243 | 200 | 76 |
| exact-session linked | 247 | 196 | 76 |
| exact-session-host-engine stock | 14 | 0 | 0 |
| exact-session-host-engine linked | 14 | 0 | 0 |
| exact-engine-js-carrier stock | 27 | 27 | 0 |
| exact-engine-js-carrier linked | 31 | 23 | 0 |

All 196 linked session failures also occurred in stock. The other four
stock failures were the repeated-answer guard and three close tests
covering a nonreading client, an aborted close and a seeded overlong
wait. The linked session package passed all seven carrier cases.
A single paired run with divergent deadlines cannot isolate a speed
difference. Each session run also reported ten failures in filtered
children. Keep those names separate from the parent comparison.

Both JavaScript runs failed 21 account fixtures at the denied IP
bind. Both timed out dropping a carrier from a callback and failed to
find ../../runner relative to engine/js-carrier. That directory is
absent in the reference tree too. Only stock failed two invocation
checks, the worker-loss diagnostic and the stalled-checker deadline.
A filtered child of the deadline test also failed in stock. Both
module-only tests passed with K, including the writer symbol check.
No linked package introduced a new failed parent test name. Both
matches_stock and integrated are false.

Both ignored Caltrain library runs passed six cases and failed one.
The seeded case at calls_tests.rs:343 expected CommitRefused and saw
a failure naming defaultLocation. Both hourly tests failed before
launch at support/mod.rs:42. Both Cargo filters stopped at the failed
Caltrain library, so the matching CLI binaries ran separately. Future
invocations use --no-fail-fast to cover both targets together.

The resident tests can call State directly. Passing a test in a binary
that links the carrier provides no evidence that those inputs reached
K. The case start_for_without_a_carrier_fails_released_calls_immediately
failed with transport error 35 on both sides. The CLI fixtures and several other targets failed
before reaching a carrier. See evidence.json for the failure lists and
output, and oracle/caltrain-cli.txt for both separate CLI runs.

The earlier eight-group library compiled for both targets. To test
that revision in scratch I included the transport renderer and used
the lead's revised assembly for Wasm arena borrowers. Refreshing the
Wasm memory view with the lead's updated runner recovered an undefined
archive page result. All 1,075 cases passed on each native arm and
Wasm, including 31 carrier cases. The larger join at aa4e82d684 failed
at the origin call to ses_under_root. Its k-only command passed the 46
shared tests before stopping at the missing selection renderer. The
earlier replay measures only the eight groups present at that revision.

### Remaining ownership and input limits

K selects the result, manages the queue and owns the lifetime of each
notice handle. The adapter retains the corresponding Heard object,
captured callbacks, backing allocation and host synchronization. An
engine reply pool needs a payload projection and a release operation
for cancellation and reset. See NOTES.md. The word loan caps growth at
u32::MAX and each byte input must fit in a single slice. A larger
native source or diagnostic needs segmented transfer. The generated
comparisons do not exercise this range. These limitations and the
failed package comparison leave carried.rs partial at rung 1.

## Independent audit follow-up

The depth limit is observable without random collisions. With every
one-hot key present, zero takes the left branch at every bit. The
final discriminator separates zero from one. Stopping one step early
makes lookup return a branch, so admission loses a valid answer. The
63-bit control passed and the 64-bit case failed on the shortened walk.

The older capacity and saved-row cases did check specific shortages,
including a 27-byte source, but never retried a growing trace. A
27-byte source needs two data cells under either rounding rule. The
first excess byte at sizes 1, 25, 49 and 73 distinguishes the formulas.
The new test also checks one word short of the exact allocation. That
catches the undersized chain before a write can corrupt another cell.
Both review mutations now have runtime witnesses in the directed batch.

The refreshed Rust traces have 2,040 operations across 20 streams.
The replay now lends a 16-word prefix, retries requests for growth
and checks 300 pending and queued tickets and a 300-row loss drain.
The underlying 4,096-word fixture is sufficient for these vectors.
The three builds and Wasm passed all 36 cases. The private message
and saved-source comparisons now compose UTF-8 boundary scalars,
invalid sequences and multi-cell inputs. Each reported 488,472 valid
and 511,528 invalid inputs. These are comparisons of the carrier byte
entries. The host still delivers an engine Reply object.

The uncached directed run on 3214567e rejected all 31 edits. A separate
three-file laser test run took the original combined program and one
copy per review mutation. It returned 106 passes and two failures
across the three entries. The failures were trace 17 on M13 and the
saved boundaries test on M6. No entry was invalidated. The result
receipt compares the full input set, including sources outside the
assembled file. Stale samples carry no current counts. The published
startup result is retained as history. The updated channel sample has
one equivalent return-value mutation and 39 fast refusals.

Comparing the same correct text cannot distinguish two formatters.
The binding probe now changes just the first returned byte of a
dedicated diagnostic after a successful K call. Replacing failed()
with the reviewer's Rust formatting gave the original text and failed
the control. The other binding checks still cover omitted calls and
default substitutions. No general claim about arbitrary equivalent
Rust rewrites follows from these probes.

The engine API's EaReply in engine/api/types.lsrk describes ranges
and a payload handle. It supplies no owned inbox store shared with
this group. The lead's SesNotice still transfers a handle. The Rust
adapter releases the payload vector and shrinks the word loan at
retirement, after K invalidates the old generation. A live channel
retains its peak capacity. The host owns elapsed time, condition waits,
file probes, captured callbacks and engine calls. The single-slice
limits still prevent a complete source claim.

The resident group's ses_called decides the route from live, retired
and dispatched flags. The surrounding actor still stores typed replies
and replay entries in Rust. In particular, captured_calls_tests builds
a CoreEngine and calls State::called directly. calls_tests also injects
replies this way. A channel-only replay misses these inputs. The CLI
cases use support::Scratch and a real resident or worker process.
These three rows still have no complete path through K.
