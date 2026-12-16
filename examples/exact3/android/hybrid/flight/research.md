# Android publication study

## Frame transfer

The existing step oracle compared effect order and live state. It
missed the helper's owned bytes. Tag 11 observes the borrowed source
and Rust's actual copy before settlement. K reports the full required size
on each copy call, including an empty success. A short destination stays
untouched. The original replay scratch held 8,192 bytes. It rejected
the unchanged Wasm control on a 13,364-byte frame. The replay now has
a separate 16,384-byte comparison buffer. Production accepts the
full slice length. The helper still receives its Vec from the caller.

The initial run of the sequence workload on this host used 104 bytes
each for the state and facts. The command was ./check.sh bench.
The shared compiler lowers the scalar read without heap storage.
Neither this microbenchmark nor the ratio of live input sizes
measures Android rendering, end-to-end allocation or process RSS.
The paired samples include the K call boundary and exclude setup.

## State and publication

The group inherited two K modules that chose the next effect while
Rust rebuilt flight state on each step, copied the frame, and ran the
original cache-reset method. The session now holds one initialized
18-word bank. K writes the identity, credit for the second take,
outstanding request, cancellation by UI refusal, recovery and copy
phase. The Rust binding stores the bank across calls. Querying the
header converts it to the frozen AhFlightState record before lending
its seven public words. The tag and integers work across both targets
without storing a slice. No compiler or shared type edit was needed.

A stale operation, ticket, session or generation leaves the pending
request in place. Overwriting a ticket cannot make a failed snapshot
apply consume two attempts. An engine rejection can leave a frame
in flight after the copy helper returns. The engine and scene still
perform the requested operations. The K diagnostic writer receives
engine errors and the unsupported colour code. Provider 25 publishes
the ordered popped visits and 26 publishes an empty prefix. The
writer calls the existing shared modules through the group join.
There is no new external library implementation or local substitute.

K emits one ordered retirement list for the product. Tests exhaust
all 256 feature combinations. The reference trace observes the
installed product's actual reset order. The adapter routes each
entry to its owning feature. In the joined path the provider of
each store clears its actual K state. The standalone header test
also covers ah_flight_reset_bank. The isolated group still sees
the reference session's Vec of roots and converts its length to a
single row at key zero. The joined package reads the actual row.

A sequence carry asks the host whether its overflow setting permits
wrapping. K either wraps or aborts publication before the host
resumes unwinding. The test uses opposite overflow-checks and
debug-assertions values. This boundary matters even though a normal
session will rarely reach the limit. The initial rollover fixture
omitted its issuing identity and correctly failed with
`AssertionError [ERR_ASSERTION]: laser_test_ah_flight_rollover`.
The first operation-5 bypass also survived with
`RuntimeError: unexpected test outcome in bypass_ah_flight_drive@5.log`.
The added live theme case requires success and rejects a duplicate.

## Evidence

The [receipt](evidence.json) records 619 calls and 406 unique traces.
Those include 82 actual byte copies. The Rust capture runs in a
scratch package with observations inserted around the original
operations. The integrated control uses the uninstrumented flight
source. All 17 cases passed on optimized native, forced sanitizer
and Pilot. Wasm replay compared the same trace. The separate Wasm
mutation control also runs the private boundary cases. Lean approved
389 of 741 sites on each target with the retained and modal
interfaces included. This leaves 352 checks at runtime. The full
parent graph built on both targets with 4,440 of 7,728 approved.

The native differential ran a million seeded settlements. Of
500,355 acknowledgements, 250,447 succeeded. Of 499,645 refusals,
249,020 succeeded. It compares each operation, verdict and persistent
word with the Rust owner. This generator favors local settlement and
stale identities. It does not simulate a million real engine calls.
The fixed traces exercise the engine path. The host checks refused
33 bypasses and 29 directed edits. The mechanical sample refused 155
of 164. [Nine equivalent edits](mutation-survivors.tsv) redirect two
identical count resets or reach an identical fallback. The stored
hashes cover code, replay, vectors, providers and compiler. This is
a sample with a maximum of 40 edits per implementation file.

## Limits and cost

The defect probes extract the original Contract constants, boot the
sessions and publish the checkbox, switch, disclosure, cover, detail,
back and tab turns. They also reproduce the second home-to-detail
sequence. The real device tests are still ignored. Tree filtering
is also exercised against K. There is no evidence here for emulator
accessibility events, pixels or the Kotlin seed. The reverse Cargo
tree contains only exact-android. The package comparison therefore
cannot establish rung 3.

The [paired samples](oracle/bench.tsv) alternate execution order
for one million live sequence queries. The first pair warms up.
Both optimized implementations verify the same checksum. Over nine
measured pairs the medians were 862,291 ns in Rust and 1,504,916 ns
in K. The median paired increase was 72.95%. Rust uses a 32-byte
enum and K uses two 104-byte query arrays. The K session loan is
144 bytes including the suspended operation. Query storage is
reused with no per-query heap allocation. The ABI and black-box
inputs differ, the host is shared, and there is no isolated noise
control. This regression does not establish system throughput or
support shipping replacement. The original Rust remains in place.

## Package comparison

Before the shared-state handoff both the stock crate and the joined
media, dialogs, delta and flight adapters passed 178 tests with 12
ignored and no failures. The joined check compares each Rust test
file with its pinned bytes before running. The narrower reference
suite passed 62 cases and the adapter passed 61, with two ignored
in each. The extra reference case runs the million comparisons.
Both products passed all four default flight cases and both
sequence-limit runs in the separate non-native comparison.

## UIAutomator host comparison

The original event filter test now runs twice in a separate native
test binary. The second copy supplies every line and XML document
to K and compares against the unchanged Rust functions. The original
Android test file stays intact. The K consumer in
[assistive.lsrk](oracle/probes/assistive.lsrk) selects the last
occurrence of each requested attribute, decodes entities in Rust
order and keeps a stack of parent indices. A foreign node contributes
a blank frame. K evaluates the initial screen, each toggle, the live
update, the cover and the API-dependent announcement requirements.
Synthetic journeys compare against verify_outside_process_journey.
The ABI returns presence and verdicts. Debug text belongs to the Rust
test harness.

The seed in common.rs mixes an input index. Both stock XML readers
accept str, so single-byte inputs pass through Rust's lossy UTF-8
conversion before either reader sees them. Numeric bounds include the
signed limits. The host tests cover deep stacks, a 64 KiB attribute,
Unicode whitespace and embedded delimiters. No synthetic case provides
device evidence. The two original ignored tests remain excluded.

For focused runs set TMPDIR to a scratch directory and run
`python3 oracle/probes/run.py assistive 500`. For a changed probe or
vector run `python3 oracle/probes/sweep.py assistive` with the same
K_PIN as check.sh. The fast stage runs fixed cases on Wasm. Surviving
faults run the three K arms and native comparisons. The package check
also compares the multiset of Rust case names and outcomes, including
ignored cases.

## Framebuffer comparison

[paint.lsrk](oracle/probes/paint.lsrk) accepts the two Android header
sizes, clips the inset rectangle and samples every fourth pixel in
each axis. A pixel can be both blue and teal. K tests the detail
banner's lower 80 rows and returns the color counts, four raw ratio
bit patterns, wait conditions and first failure. The inactive-route
test's XML reader has distinct behavior for foreign nodes and quoted
angle brackets. Stage 5 of the tree consumer implements that reader.
The full witness still needs two actual GPU captures and the modified
Kotlin APK.

The oracle takes the raw header logic after the adb call and checks
its text against the stock source. It calls sample_region and
verify_active_route_paint directly on successful input. A rejected
header or empty sample is compared with the Rust panic outcome as
a class. Rust diagnostics and Android timing are outside this check.
The K entry accepts integer parameters only. Generated cases compare
the ratios by bits. Fixed inputs straddle the 1%, 25%, 65% and 85%
thresholds and include joint blue and teal matches. Two of the 40
mutations add a redundant assignment on integer equality. See
[the recorded equivalences](oracle/probes/equivalent.tsv).

The probe harness supplies one decoded byte per input byte, fourteen
u32 words per retained node plus a sentinel, and a u32 stack slot for
each possible node start. The paint sampler needs eleven u64 output
words and reads the original bytes in place. These are test costs.
Neither consumer changes the production query benchmark.

## Dependence on K results

The isolated adapter splits byte frames, popped visits and ink loans
at the u32 element limit. Only root and role presence is needed, so larger
lengths saturate. The scratch harness also forces seven-element
loans, checks the frame against the original source buffer and tests
duplicate visits, u64::MAX and empty replacement. No multi-gigabyte
allocation was attempted.

[answers.py](oracle/answers.py) checks the binding inventory against
the eight entries in setup.py. In the targeted scratch build it
challenges a scalar result after the K call, leaving output writes
intact. Each selected case must fail. A second variant substitutes
a Rust scalar for that result after checking it equals K on the
fixture. The case passes again, so the dependence check rejects the
substitution. Each variant runs as a separate process using the same
compiled switches. The joined package has neither switches nor
witness expressions. The 33 earlier skip tests run independently.

## Steering run results

The check ran before edits and once for each coverage note change.
The release counts above were unchanged on compiler 3214567e49.
All 190 stock and linked test names and outcomes matched. All eight
return substitutions failed the dependence criterion. The five
release mutation tables retained their original pin and results.

| Test build | Native Lean approved | Fixed tests on three arms and Wasm | Native differential | Host tests passed | Mutations refused |
|---|---:|---:|---|---:|---:|
| Assistive | 132/254 | 3 | 1,000,000 logs and 1,000,000 dumps | 4 | 40/40 |
| Paint with shared parser | 186/335 | 2 | 1,000,000 dumps and 1,000,000 frames | 2 | 38/40 |

The paint build includes the assistive parser. Each native binary
also reports one ignored Android test. The [host input examples](repro/)
passed one three-arm test apiece. Both device rows remain partial.

## Shared state handoff

The prior comparison installed four providers and measured the length
of a Vec to synthesize a root directory. In the nine-group build,
delta owns AhNodeRows. The adapter borrows the directory and word
capacity directly inside the disposable module. K reads key zero
including the difference between an absent key and an empty list.
The original directory and ID cursor survive refusal.

The navigation installer expects the two original assignments in
the flight template. The earlier helper hid those sites, which would
prevent the parent installer from binding the shared owner. Those
sites now reach one AhPoppedVisits bank. Delta reads its published
prefix. The test-only conversion for a reference session is isolated
in [standalone.rs](oracle/standalone.rs). The face reset now acts on
the live cursor. It discards both sent and pending state.

[Reset controls](oracle/reset.py) isolate a request inside the
original recovery test. A thread-local request number is inserted
in a disposable build after the package comparison. This distinguishes
six delta directories even though they all call ah_index_reset. Each
of the 17 requests has an early return, a changed return after the real
call and a Rust success substituted after the change. Request 13 has
three such checks, for the dialog projection, hidden membership and
tail. A substituted success makes the Rust case pass, which violates
the check's requirement that changing the K result must fail the case.
The harness restores both files after running the controls.

[Owner comparisons](oracle/owners.rs) use the published Rust adapters
for visits, messages and frames and call the retained, modal and
invoker exports on the same generated sequence. Rust values supply
expected prefixes and ordering. Cases include duplicated IDs,
placeholder bits, lossy UTF-8 diagnostics, zero-length replacements
and a split frame reused after a longer publication. These checks are
separate from the unchanged package tests. They do not simulate a
million UI turns. Large logical counts beyond one shared prefix need
the owner interfaces described in [NOTES.md](NOTES.md).

The five authored K files and their fixed replay and vectors did not
change. The original compiler pin, hashes and mutation tables remain
in [sweep.json](oracle/sweep.json). The check separately pins the
two extra imports, their module, the integration scripts, manifest
and sweep driver in [seam-inputs.json](oracle/seam-inputs.json).
It verifies the old join digest after removing exactly the two new
imports. No fresh mutation result is claimed for this handoff.

The [handoff run](evidence.json) matched all 190 original outcomes
by name, with 178 passed and 12 ignored. The joined package passed
one extra private text reentrancy case. Both tier-2 runs passed all
11 cases. The navigation probe passed on both builds and detected
both missing publication and missing read. The recovery test detected
all 19 skips and all 19 substituted results. One million owner
sequences matched. The paired timings above concern only the
unchanged flight query. They do not measure the nine-group package.
