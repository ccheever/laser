# Transport audit response

The reviewer found five gaps in the checks and vendored sources. The
review found no incorrect directory result. The highest rung stays at
2 for all seven rows. The live comparison and the unfiltered package
verdict have separate results.

## F1. Prove the directory adapter uses K

The previous standalone comparison could call K directly while an
adapter returned Rust answers throughout. The new check first compares
one adapter entry with the pinned Rust result. It then changes a byte
or the containment flag after a successful K call in that same entry.
Both the call and a visible change to the result are required. The
ignore test reads the file and resets it between trials.

Both `measure host` and `measure generated` run this check. The harness
enumerates all eight entries from the adapter source. It tries returning
the Rust answer before K and substituting it after K for each entry.
It also builds the reviewer's Rust-only replacement from directories.rs,
digest and std::path::absolute. All 16 individual substitutions and both
whole-module runs must fail at the intended observation. After the
unmodified Cargo suites, a separate test in the installed module repeats
the eight observations and requires a failed test with the Rust-only
replacement. The temporary changes are confined to the build tree.
See oracle/witness.py, oracle/witness.rs and oracle/watch.rs.

## F2. Gate the comparison independently of rung 3

`./check.sh` writes `$CARGO_TARGET_DIR/transport_k/evidence.json`.
Benchmarks go to bench.json beside it. Published copies are updated
explicitly. The scripts take the toolchain and trees from the environment.

oracle/integration.py compares sorted test names and statuses, including
duplicates and ignored tests, counts, nested summaries, failure names in
both directions and Cargo exit codes. A nonzero exit is allowed only for
matching named failures in the unfiltered exact-session package. The
assigned targets, explicit ignored lease, dependent, supplemental registry
and directory probes must pass. Six negative controls cover a changed
failure, a changed result digest, an unexpected exit and matching failures
in each of the three mandatory suites. The two unfiltered Cargo commands
still exit 101 with the same eleven failures. The evidence keeps both
diagnostics and sets rung3.ok to false.

## F3. Bind the sweeps to the inputs

All three implementations gained tests. The client also changed how it
publishes the size of a stored refusal. The sweep used two jobs, 40
mutations per file and a focused wasm32 replay before the full Laser
test. It rejected 39 absolute, 38 directory and 38 client mutations.
There were no timeouts. Each kmutate invocation returned 1 for the
survivors. mutation-survivors.tsv explains the five equivalent changes.

oracle/sweeps.py compares the inputs before and after the sweep and
checks the recorded fingerprints during normal verification. The manifest
covers the actual compiler binary and pin, platform, source and staged
modules, shared and vendored K, vectors, scripts read by the sweep,
generated tests and result tables. A different platform keeps the
original binary identity with a separate local digest. An isolated
copy rejected independent changes to the seeds, renderer, host lease
code, shared log and absolute path code. The normal check also records
the integration harness separately.

## F4. Refresh the host timing conversion

vendor/host/edit_timing.lsrk now matches session/host. The check compares
all 12 vendored host K files by content when the sibling tree is present.
The eight base providers match snapshot 007. oracle/timing.lsrk exercises
the exact joined host conversion with a finite value that overflows on
scaling and with 0.125 seconds. The expected JSON bytes are `null` and
`125.0`. The timing path is independent of the four lease tests.

## F5. Exercise the ancestor walk and socket fallback

The old generated run accepted E4 and printed `1000000 335122`.
The replacement requires the generated stage itself to reject E4 on
InvalidInput. The check injects the exact change into K, recompiles the
archive, and runs the same executable source against that archive.
A million NUL-containing socket paths compare the fallback with Rust.

oracle/walk.rs also compares a million generated ancestor walks. The
reference uses the pinned canonical_destination body with its one
filesystem lookup replaced by a deterministic callback. Both sides see
the same lookup responses. The comparison includes raw path bytes, error
kind, text and OS code. The outcomes were 174,046 root prefixes, 175,071
intermediate prefixes, 313,248 full prefixes, 204,176 permission errors
and 133,459 missing paths. These supplement the eleven original generated
comparisons and 29 live filesystem cases.

## Client follow-up

The Rust client keeps every refusal for later snapshots. K retains the
same history in pages with up to 16 rows each, allocated on demand.
The reserved size now travels in the K append plan through publication.
K also handles reply boundaries, retry and refusal through the vendored
host reader. The client row stays partial. Rust still provides descriptor
I/O, buffering, API request serialization and reply decoding, foreign
payload projections and Debug text. See BLOCKERS.md for the ABI limits.
