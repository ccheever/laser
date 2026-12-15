# Process group study

[observed] The first slice exercised 265 Rust answers including all 28 override names.
A scratch test beside the original private bodies extracts those names, adds deterministic
near misses and records stop conversion and character boundaries. The reference stays intact.
The suffix view keeps validated bytes with their caller. It avoids the allocation until
a Rust String is requested. No claims here cover malformed logs.

[observed] In oracle/bench.csv seven alternating pairs on 4.1 million name checks per
sample produced identical counts. The baseline includes the generated ABI call and
one process for each arm. Peak process RSS includes startup. No allocation per name.
The filter was slower through K. There is no integrated speed or parity claim.
The initial laser test link reported "could not load TAPI file ... libSystem.tbd:
malformed file" on SDK 27. The system linker passed all arms.

## Lease

[observed] The job makes lock ownership independent of descriptor contents.
Cancellation consumes the outstanding effect before dropping an unpublished
temp or unlinking a published holder. Unlock precedes close. Simulated fault
tests cover each stage. The real adapter uses a private file slot and a named
temporary file. It retains the service's error text for system failures.
The differential compares busy diagnostics, a saturated expiry, and the
corrupt-holder refusal class. Column-level serde diagnostics and arbitrary
holder sizes are open. Base 006 provides the ordered reader and skip operation.
The host owns the test byte slab. No borrowed view survives a call.

## Command progress

[observed] Real shell output and callback results supply the replay.
The replay schedules a synthetic fast exit to avoid wall-clock races. It checks
signal-before-wait, observation, CPU ceiling, split logs and UTF-8. K now
requests initialized growth and closing each resource. Signal registration,
watch setup, Rust command handles, the panic guard, OS errors and the conversion
of output fields into the Rust Output remain in the host. Cancellation is
cooperative between replies. There is no claim for a host crash.

## Reaper

[observed] The same unmodified test now passes via operation 3 in a private
temporary directory. Test-only completions check both kinds of mismatch,
no leader, group disappearance and timeout text. A stale leader never reaches
a nonzero signal. The fixed scratch allowance in the test driver bounds
the directory snapshot. A large read refuses reuse. Missing leader behavior
relies on trusted records as in the original. Failure in the wide ps test
still reproduces through the K identity predicate.

## Cargo configuration

[observed] The real adapter runs the three pinned configuration tests with
the original bodies replaced. Fixed digest vectors compare K framing, iteration,
cycle handling and SHA-256 with Rust tree::digest. The reader is base 006
with its own event layout. A traversal that copied a path prefix with a
mutable end failed Lean. Passing the length as a helper parameter succeeded.
The ABI for SHA-256 remains separate so the original vendored module keeps
its indentation. This costs one extra call per digest. Error text for TOML
syntax and unusual path encodings, relative roots, normalized components
and inputs over storage bounds are weaker than Rust. The harness does not
establish parity for arbitrary Cargo configurations.

## Watchers, commands and fixtures

[observed] The first watcher driver borrowed the state across a closure that
mutated other driver fields. Copying the request cured Rust E0500. In the
host the pipe and spawn mutex loan ends immediately after spawn. K supplies
the command, gate retries, identity record and five second cleanup policy.
The original panic guard in Group and the actual signal-hook storage remain Rust.
The Rust adapter selects the environment source for the toolchain file and
performs filesystem checks. K parses the channel, resolves path components,
formats capture results, constructs shell arguments and chooses the environment
scrub. Config syntax diagnostics differ.

[observed] The first fixture replay disagreed at row 339 in all three arms.
The Rust generator reused a previous mode's rustup directory for a new
inherited environment. The generator now uses one root per inheritance mask.
K chooses the variable source IDs and visit count. Filesystem discovery and
the final loop applying the declared variables remain host operations.

## Integration results and limits

[observed] Median times for the original seven optimized pairs were
16.477 ms for Rust and 29.665 ms for K, with 1,480,000 matches per run.
Both peaks were 2,113,536 bytes. These samples predate the reader split.
The exact-loop process files call no piece-table API. The local K helpers
cover Unix path splitting, decimal formatting, suffix scans, UTF-8 replacement,
duration saturation, command formatting and the Holder schema. Base 006
provides JSON, TOML, Unicode, numeric conversion and SHA-256.

[observed] Linking with units exposed duplicate text exports. A shared text
import alone then broke the reader's no_alloc certificate. The K callback
for include expansion keeps that proof local. The lead's combined probe
with group launches disabled passed native and Wasm Lean (1,297 approved,
1,157 residual each), all three test arms, 89 records, 503 fields, 978
scheduler observations and 4,897 unit observations. That probe tests the
joined modules and layouts. The standalone driver also exercises both
nested libraries. No combined business-logic overlay has been established.

[observed] The selected stock and adapter tests both pass 12 of 13.
The remaining test expects the nonce to survive a shell exec. It is absent
from the wide ps output on this Darwin host. This failure remains visible
in evidence.json. Cargo metadata lists no dependent. No rung 3 claim.

The differential is selective. For config rows Rust tree::digest hashes
an explicitly supplied traversal and the malformed classes are fixture
expectations. Three unmodified process tests check actual traversal. Busy
errors compare the corrupt category only. Synthetic completion streams
test transitions and expiry boundaries without claiming exact wall-clock
traces. Fixture vectors compare assignment sets and visit counts. The
fixture tests separately check key bytes and buffer capacities. The pinned
test binaries exercise original OS calls in private temporary directories.

## Reruns and mutation results

[observed] The last full group run recorded 33 tests in evidence.json,
362 replay rows, 278 direct Wasm comparisons and 14 named faults refused.
The test-only additions for reader destinations and root precedence then
raised the three-arm replay to 35 tests. See oracle/final-replay.json
from `bash check.sh fault`. No production K changed between those runs.
The aggregate still exits 1 because of the stock and adapter failure.

[observed] The per-file kmutate logs in oracle/*.tsv retain 140 sampled
trials across 11 files. 134 refused and six equivalent mutations are
explained in mutation-survivors.tsv. These samples span checkpoints.
The policy log predates the initial import line, and the commands log
predates moving channel lookup to reader_services. The TSV line numbers
refer to those sources. The policy sample was 40 and the other samples
10 each. They do not exhaust the space. For a current sample from this
directory use `kmutate FILE.lsrk --root . --run 'bash check.sh fault' --max 10`.
Rerunning the same samples after adding boundary checks caught all eight
fixture key changes, the three include and channel changes, the three
candidate path changes and the final whole-second deadline change.

[observed] The full lead run in a disposable copy at the integration merge
failed with LSR0203 on duplicate base_compare from the earlier process
snapshot. The corrected graph passed the separate combined probe above.
The additional native check in oracle/joined.json links the actual
lo_process_step from that graph to prefixed reader operations and a
separate K SHA-256 library. It checks that changing a child config changes
the hash and reverting the change restores the hash. This isolates the
cross-library calls from the failing stock process test. The full lead
check has no passing result.
