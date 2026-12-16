# Transport port observations

## Baseline

The inherited graph implements transport policy, worker scheduling,
bounded reads, decoding, head verification and archive callbacks.
It borrows storage and returns offsets. LLP 0041#what-the-ports-taught-us
and LLP 0041.004#one-decision-before-verification motivate separate
progress and publication, u32 indices and u64 sizes. The shared API,
trust, base and storage implementations come from the lead's graph.

Run `./check.sh bench` for seven alternating pairs with a second Rust
process as a noise control. Each process runs a million calls over
eight labels and accepts 500,000. The median elapsed times in
[the raw run](oracle/bench.txt) are 60.55 ms for Rust, 13.71 ms for
K and 71.33 ms for the Rust control. Median peak process sizes were
5,996,544 and 5,947,392 bytes for Rust and K. Rust splits the version
into a vector while K scans borrowed bytes. Process RSS includes
the linked program. These samples on a busy machine show wide
variation and establish no shipping performance claim.

## Commit storage

The Rust API returns a BTreeMap snapshot and observes key order during
archive verification. The K parser now uses the shared part index to
replace duplicate bindings and publishes sorted offsets into the commit
loan. A comparison against a three-key Rust map distinguishes component
ordinals from lexical order. The driver keeps the byte block and table
alive until the last callback returns. It allocates a map only for the
public parts_map snapshot. The public serde Deserialize trait remains a
separate Rust entry point. It can admit unchecked records, so routing
that trait through the validating parser would change the interface.

## Worker handoff

Each operation used to expose a five-word private schedule directly.
The shared request now retains the receiver generation through spawn,
waiting and the second clock observation. Cancellation retires the
receiver without waiting on a stalled kernel call. Wasm replay rejected
a wrong generation, a wide value with matching low bits and delivery
after cancellation. The channel is private to one invocation. The OS
still owns task execution and the worker's cloned handle.

## Release paths

The checked Unix root selector uses the shared path writer. A leading
root or CurDir component is removed before opening a confined path.
Internal separators survive. Without a matching prefix, even trailing
separators survive. The observer replaces directory and read_at only,
recording the original relative bytes and selected handle. It uses the
pinned trust limit and compares both for 17 fixed inputs and one million
generated Unix byte sequences, including NUL and invalid UTF-8. The
eighteenth fixed case checks the commits directory and record limit.
The host still performs path resolution. The earlier checked root
failure stays a refusal and no read bytes are published.

## HTTP header lifetime

The overlay previously collected all Content-Length values into a second
vector of owned byte vectors before K saw the response status. The driver
now separates the response into header and body loans. It advances the
header iterator only on K request 1. The host HTTP library still parses
wire framing, and the TLS library still constructs the trust store and
authenticates the peer. The port does not contain a K TLS stack.

## Published rows and the Unix boundary

After the shared record handoff, the HTTP pass replaced provider choice
with xtc_download_config and projected XtcTlsConfig into the suspended
root request. An explicitly empty bundle still overrides the fallback.
The path copied into the worker uses the raw OsStr spelling. Only the
diagnostic uses lossy text. The nonblocking reader acquires the single
file slot after open and retains the generation through retries and
cancellation until the close reply. The deadline sample still comes
from the worker's monotonic epoch. The network library creates actual
certificate objects and chooses the authenticated TLS connection.

For release, the selected part now goes through a pin request before
the fetch. XtcArchiveTransfer retains the hash, size, callback phase,
data slot and file slot. Binding IDs are rank plus one in the live
decoded table. The core manifest still checks every pin. Successful
validation constructs XtcVerifiedArchive before the accept callback.
K retires the result slots on failure and after transfer. These slots
reference borrowed storage. File payloads and public return values
still have Rust owners. An unchecked serde record can name an archive
outside the shared pin's representable range. The adapter preserves the
unchecked entry rather than silently validating it on deserialization.
Stage jobs now hold the file slot through interrupted or partial writes
until a sync transfers ownership or the host drops an unpublished file.
A failed directory sync after replacement keeps its distinct diagnostic.

For fetch, a held directory and each independently moved worker clone
have separate leases. The file reference is dropped before its lease.
The waiting thread uses XtcDirectoryRead to settle one outstanding
ticket. Its cancellation cannot release a worker's directory and a
late result cannot change the caller's progress. Binding state and
policy use shared Origin, Directory, Download and TransportPolicy rows.
The host still gives K a URL loan, the Instant samples and the actual
file or network results. Caller-supplied closures remain Rust values.
No tests on this host cover a Windows filesystem or a Linux trust store.

## How to reproduce the checks

The group stages the published modules without changing the aggregate
assembler. On aa4e82d684 the unmodified transport assembly stops with
`transport must stage the dependency xtc_download.lsrk in its join.order`.
Its search list also lacks xtc_transfer.lsrk. The group uses temporary
links to those original sources, then calls the same assembler and
the lead's stock comparison. The published modules each have one
definition. The isolated catalog and client consumers only require
wire.lsrk, so the object name writer now lives in route.lsrk.

The current controls derive the required names from the installed driver
and inline adapter calls, then assert equality with the K export list.
The unchanged dispatch must reproduce all stock vector bytes. Every name
gets an omission, a changed scalar after the native status check, and
a one-shot perturbation. Each must reach the named branch and produce
a panic or changed transcript. Then a separately linked Rust executable
keeps the real call and substitutes the projected stock scalar at that
observation. The same one-shot perturbation must lose its effect. A
branch marker and byte-for-byte restoration of the original transcript
are required. A crashed control build or a missing marker fails the check.

The stock projections in oracle/transport_impact.py use the original Rust
fixtures, recorded bytes and operation ordinals. The test changes one
scalar. It keeps output loans intact. It establishes influence at these
bindings on the selected inputs. Only the joined Cargo audit establishes
that a dependent called a binding.

## Investigation log

The inherited run passed its 850 fixed vectors and protocol test and
11 million generated cases. I stopped that superseded run during the
old mutation phase (exit 143). The paired timing helper initially
resolved to the lead's module and failed with `ValueError: invalid
literal for int() with base 10: b'38763250 500000\\n'`. The distinct
label_bench module produced the seven complete pairs. A similar name
collision during controls reported `ImportError: cannot import name
'instrument' from 'impact'`. The group module is now transport_impact.
A first numeric substitution run timed out after 120 seconds. For
operation results the replacement now ends the request or returns
invalid operation 255. A timeout never counts as a detected fault.

The pre-handoff check refused all 203 seeded changes, passed the 96
toolchain tests and exited with `RuntimeError: joined check failed, see
rung 3 for the Cargo outcomes`. The CLI had 166 passes and one failure.
The new stock comparison keeps both test outcomes. No fixture or
shipping Rust source was edited to remove a failure.

## Mutations and stock fixtures

The earlier independent sweeps sampled six edits in each of the nine K files
changed in this lane. The first deadline sample accepted a weakened
operation guard. The first CA sample missed the last usable generation
and repeated cancellation of a pending close. The stage sample accepted
two edits to its start guard. An invalid object ordinal reached the
name writer, and two archive edits admitted an unknown component or a
corrupt phase. A second archive run still missed a changed phase guard
until the test tried zero and a wide phase with the same low bits.
The route sample admitted a bad location or cutoff. New private probes
exercise each of these cases. The final 54 samples all failed replay.
Among the 36 retained samples for unchanged files, the top-level
mutation-survivors.tsv explains the one equivalent head decoder edit.

The first stock comparison read the unindexed Rust export directly.
The original pack_test.py:616 ran git ls-files and got exit 128 with
`fatal: not a git repository (or any of the parent directories): .git`.
Stock had 95 passes and failed hourly_origin_retains_complete_records_and_shared_parts.
The overlay had 96 passes. I stopped that audit before running the CLI
again, kept the differential running and repeated the integration
stage with a scratch Git index. For a plain source export the check
now builds the index in a temporary copy before invoking the lead's
adapter. It does not change the source export, tests or expected output.

The indexed retry exposed a second problem. Cargo finished the stock
build in 1.06 seconds and reused the old archive executable. Its
compile-time CARGO_MANIFEST_DIR still opened the unindexed export.
The same git command exited 128. I stopped the invalid comparison and
rebuilt from a scratch copy with fresh modification times. The check
now compiles the stock archive suite with --no-run and checks the
manifest path in the emitted executable before running either suite.
The 96 stock tests, including that fixture, passed on this build.

## Independent checks after the archive pin operation

With the pin operation added, an input with a bad operation number
also had no transfer slot. The slot check independently rejected it.
The first seeded run stopped after 182 refusals with `seed 182
('if op==0 or op>7 or job[5]!=as_u64(parts) or job[6]!=as_u64(usage)')
failed: node run.js`. The changed program exited zero. Cancellation
requires a valid operation before releasing the transfer. A new
private test cancels that malformed request, distinguishing the
operation guard from the later slot check. Both the differential and
the indexed integration stage were run separately for the final
receipt. Compare the two source digests, pins and imported module
digests before pairing results. The private test only changes replay.

## Second pass with shared mutable rows

I reran the whole baseline on 3214567e before changing source. The
isolated Lean count was 2,734 approvals and 1,359 residual checks.
All twelve generated families, 869 fixed vectors, the private suite,
64 controls and 210 seeded edits passed. The audit returned 1 with
29 of 32 transport names and the matching CLI failure below. The
baseline receipt is in commit 3947ef7b52.

The PEM decoder now publishes XtcSpan rows into a loan supplied by the
caller. Rust gives ureq each DER slice directly from one backing buffer.
The extra allocation and copy per certificate survive only in the Rust
comparison harness. The typed local test array accepts a direct
as_mut_slice call. A chained take_mut failed with LSR0107. A sentinel
after the usable rows checks the destination boundary.

The release protocol consumes a foreign Manifest.parts iterator. K
checks the count, then compares ordered keys and corresponding digests
and sizes with the sorted commit table. All callbacks still see the same
order. I replaced a second copy loop in the test with two independent
name writes after the nested loop failed the Lean cutpoint check.

The fetch binding hands the host a progress label and the requested CA
variable as byte loans. Each Instant sample uses a local reference.
No process-wide epoch or Rust table of progress labels remains.

The focused comparisons covered 110 HTTP, 103 release and 85 fetch
fixtures, plus 10,000 draws per generated family for each iteration.
The fast Wasm runs used 69 PEM, 25 archive and 84 route fixtures. The
full test below retains the original three arms and all fixed vectors.
All 119 distinct positive witnesses passed the small Wasm runner before
the seeded checks. The 21 remaining seed IDs now point to assertions
observed during the pre-change baseline. The offset seed now mutates
the matching start field of the typed span.

The first sweep left five changes undetected. A private DER test checks
that decoding a recognized non-certificate leaves the backing untouched.
Negative archive tests now submit an invalid action and short reply,
then finish an unchecked pin with no typed archive to release. A path
test supplies a destination shorter than the blob basename. The remaining
equivalence is in mutation-survivors.tsv. The new receipts bind test
code, vectors, joined K, compiler and vendor content to their outcomes.
The twelve unedited files retain their historical results and pins.
The control linker initially looked only in release/deps. This Cargo
build places dependencies under release/build as well. Both search
paths now feed the same per-entry builds.

## Limits on the evidence

The bounded CA reader accepts at most 4 MiB. K publishes no unbounded
arena across the call boundary. The body reader uses u64 offsets and
separate reads. The host's Vec holds the bytes. Direct arbitrary-size
JSON, label and URL parameters still use a single ABI loan. In particular
the verify_head message buffer reserves the input length plus 80.
Multi-loan parity near 2^32 has not been established. The archive
protocol assumes at most eleven named components. Direct serde
construction may supply names or counts outside the validated domain.
No production row is complete. None of the interfaces has a floating
parameter. The debug build flag controls CA policy, key discovery
and tracing. It does not select arithmetic overflow behavior.

## Results before the independent review

The group check used K 3214567e and Rust fa6a2bcc. The differential
passed. The joined audit exited 1. The top-level failure in
[evidence.json](evidence.json) includes the real CLI exits and both
diagnostics. The earlier failed run is identified separately.

| Check | Observation |
|---|---|
| Lean, isolated | 2,749 approved and 1,354 residual runtime checks |
| Lean, joined | 6,701 approved and 3,170 residual runtime checks |
| Native differential | 12,000,000 generated comparisons across twelve families and 869 fixed vectors |
| K replay | 869 vectors and one private protocol test on each of the three native/Pilot arms and Wasm |
| Independent Wasm edits | 210 refused, with 210 pinned assertions on 119 distinct witnesses |
| Native controls | 32 skips, 32 changed answers, 32 one-shot probes and 32 stock-return builds detected |
| Fresh K mutation samples | 119 refused, one equivalent route edit and no timeouts. The focused stage caught 115. |
| Retained historical samples | 71 refused and one equivalent head edit in twelve files |
| Shared commit, deadline, origin, archive, download and transfer probes | Nine tests on three arms and Wasm, 41 invalid calls refused |
| Cargo exact-toolchain | Stock and overlay each passed 96, failed zero and ignored zero |
| Cargo exact-cli | Stock and overlay each passed 166, failed one and ignored zero |
| Repository check | 22 of 22 cap tests, zero LLP errors and zero unchecked references |

In the preceding pass, the lead's checker rejected the saved shared report hashes from the
other host with `transport missing or stale shared report for commit`.
I reran the six original probes in a scratch mirror. Only the host
field differed from the lead's receipts (27.0.1 here, 27.2.1 there).
All six new hashes matched the differential exactly. The unmodified
check_receipt accepted that earlier differential with 210 expected faults. The six fresh shared hashes in the current receipt match those
same-host reports. The full receipt keeps its failing joined status.

The 12 toolchain and 21 CLI suites matched stock on test names, suite
counts, exits, passes, ignores and failure names. Neither stock run
logged a K binding. The overlay used one artifact fingerprint for both
crates. The loopback test logged five K URLs, 42 transport steps and
15 remaining-time samples. Across the 96 tests, 11,979 completed calls
reached 29 of the 32 transport host bindings. The three missing entries
were xtc_release_decode, xtc_release_read_reason and xtc_roots_text.
The public decode binding is distinct from calls within the K graph.
The other two format errors or CA paths that the integrated tests
never sent through those host entries. The complete joined graph reached
137 of 162 host bindings. Its audit correctly returned 1. It rejected
162 single omissions, a complete bypass and a stale artifact.

The CLI called xtc_release_time once. On both stock and overlay Cargo
returned 101 for every_cli_id_is_produced_by_its_fixture. At
cli/tests/fixtures.rs:237, push.evolution-refused expects “The candidate
failed the persisted-state compatibility check” but cli/src/ops/release.rs
produces “The candidate failed the compatibility check”. Both complete
diagnostics agree after removing the thread ID. The supplementary web
result in the lead's research also has missing build tools and publication
differences. That suite was not repeated by this group.

No row was promoted. The unmodified fetch test remains replayed. HTTP,
release and fetch remain partial, covering 1,285 lines. A host binding
audit, a clean dependent and replacement of the remaining Rust-owned
work are still required. The shipping Rust tree is unchanged.

## Independent audit follow-up

See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for reproduction of F1
through F3. No production wrong answer was reported. The original
transcript check failed when the fixtures changed. A byte comparison
found only insertions after original rows 486 and 601. Both errno
fixtures are checked even on a machine which produces only one.
The fixed run now comes before the generator. An isolated M4 copy
failed both Wasm commands on the new deadline.

The error adapter used to read two CA variables on every Linux rustls
error. K now requests the keys by name only after recognizing the empty
store. The original classifier, both CA keys and all four combinations
of presence are covered by the Rust comparison. A short diagnostic
initially trapped when replay tried to read a full prefix. Checking the
length before comparing the prefix fixed this in the test.

The first Cargo artifact search only collected rlibs. rustc could
not resolve serde_derive until the search also collected the reported
dynamic library directories. A separate checkout and initially empty
target passed build without Rust sources configured, then fixed and
controls. The group uses the shared driver's indexed stock copy and
fresh reference target for the joined audit.

In the first follow-up sweep attempt, duplicated head test setup in
the record guard shadowed its buffers. Unchanged Wasm trapped and
kmutate correctly seeded nothing. The wrapper had read stale TSV
files left by the previous run. I discarded those receipts, corrected
the test and made the wrapper require new output. The unchanged
full replay and the four affected sweeps then passed their baselines.

Of the seven refreshed samples, 273 edits failed in the focused
stage and another four failed the full replay. Three equivalent
edits remained. The other eight files retain 149 refusals and one
equivalent edit. The first-pass receipts for errors, settings and
stage predate additions to the other four families' guards. Their
original input hashes are in sweeps-audit.json. The current receipts
for protocol, request, head and record are in sweeps.json.
The three previous 40-fault samples keep their original manifest
in sweeps-previous.json. The other five six-fault samples have source
and compiler pins only.

The first joined check after merging 31a620780c failed verification
with unknown XtcStampNanos, XtcComplete and storage operations.
The group assembly now uses storage/imports.lsrk and the published
parent, complete and index modules in its scratch build. That passed
Lean, then the shared instrumenter rejected the additional storage
bindings with the following assertion.

```
AssertionError: (set(), {'xtc_cache_payload', 'xtc_cache_pack', 'xtc_place_chain'})
```

Those are the three additions already requested in storage/NOTES.md.
The transport launch script extends the required set by exactly those
names before running the shared driver. It keeps the entire original
set, the per-entry omission controls and the stock failure comparison.
The two runs above each passed the differential including all 210
pinned edits. Their aggregate failures occurred before Cargo.

### Timed archive case

The [parallel run](evidence-parallel.json) at 5eb447c48c compiled
all 210 independent Wasm edits and rejected them at the expected
assertions. It ran the stock comparison concurrently with those
workers. Stock passed all 96 toolchain tests. The overlay passed
95. In seeded_optional_parts_share_the_origin_deadline the return
code was the expected timeout but the first directory was absent.
The inner panic in toolchain/tests/archive.rs was

```
archive.rs:638:5:
assertion failed: fetch.cache.join(&parts[0].hash).is_dir()
```

The test gives both fetches one 800 ms budget and delays each
response by 480 ms. The run logged 11,842 transport calls to 28
bindings, with xtc_http_error also unreached. Both CLI runs passed
166 tests and failed the same fixture. The independent call audit
required 165 entries. It observed 139 in the toolchain tests.

For a direct rerun the append-only audit files must already exist.
The first launch attempts failed at xtc.rs:2485 on missing files.
With the log destinations created as in the shared driver, the same
instrumented archive executable passed the original test three times
in isolation (1.09, 1.05 and 1.08 seconds). This establishes an
intermittent failure. It does not establish its cause.

### Final serial run at 5eb447c48c

The default `./check.sh` on a clean local checkout exited 1 at the
joined audit. The [serial evidence](evidence.json) records a passing
rung 2 and the failed rung 3 separately. The vendor check matched 31
files including snapshot 007. The six shared probes ran again.
On compiler 3214567e and Rust source fa6a2bcc the results were

| Check | Result |
|---|---|
| Lean transport | 2,753 approved, 1,354 residual |
| Lean joined | 6,909 approved, 3,395 residual |
| Rust comparisons | 876 fixed and 12,000,000 generated, including 9,601,329 in the refusal or alternate-route bins |
| K replay | 876 fixed and one private suite on each of the three arms and Wasm |
| Adapter controls | 32 skips, 32 changed answers, 32 probes and 32 stock substitutions detected |
| Seeded edits | 210 verified refusals on 119 witnesses, reusing the matching parallel receipt |
| Joined controls | 165 positives, 165 single omissions, all skipped and stale artifact detected |
| Toolchain | 96 passed, zero failed and zero ignored on both sides |
| CLI | 166 passed, one failed and zero ignored on both sides |

All twelve toolchain and 21 CLI suites matched stock, including test
names and failures. Stock logged zero K calls. The two overlays had
the same artifact fingerprint. Toolchain reached 140 of 165 bindings,
including 11,973 calls to 29 of 32 transport bindings. Missing in this
group were xtc_release_decode, xtc_release_read_reason and xtc_roots_text.
The original loopback case retained its five URLs, 42 transport steps
and 15 remaining-time samples. The archive deadline case passed.

The CLI reached xtc_release_time once. Both CLI runs exited 101 at
cli/tests/fixtures.rs:237 with every_cli_id_is_produced_by_its_fixture.
The fixture for push.evolution-refused expects “persisted-state
compatibility check” and the command emits “compatibility check”.
The aggregate audit still fails on uncalled bindings. No row advances
beyond rung 2. No native Linux rerun was available.
