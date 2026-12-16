# Android publication study

## Frame transfer

The existing step oracle compared effect order and live state. It
missed the helper's owned bytes. Tag 11 observes the borrowed source
and Rust's actual copy before settlement. K requests the full size
before copying, including an empty success. A short destination stays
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
entry to its owning feature. In the joined path media uses the shared
live set, dialogs use the modal, invoker and frame interfaces, and
delta supplies its checked frame view. The standalone header test
covers ah_flight_reset_bank for the remaining K stores. Delta and
other features still back some of their own caches with Rust maps.
Those banks have no integrated K storage claim here. The adapter
lends the single root row with its existing length at key zero.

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
370 sites on each target and left 341 checks at runtime. The parent
release graph built on both targets with 4,153 of 7,313 approved.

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

On the selected native product, both the stock crate and the joined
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
