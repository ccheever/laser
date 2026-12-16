# Session engine host

Interface plan for the pinned Rust crate. Coverage records delivered behavior.
The se_ prefix identifies this crate. There is one state per host. The host
executes filesystem, session-client, scene, diagnostics and callback requests.
K decides the next request, what to retain, when to publish and how to fail.

| Rust public item | K interface | Owner |
|---|---|---|
| Interim, Interim::launch | se_start, se_capture, se_directory, se_read, se_design, se_digest, se_copy | K launch sequencing, host lends client and app resources |
| Host::about | se_about | K initializes state, caller borrows foreign descriptor |
| Host::send, Host::send_journaled | se_act, se_checkpoint, se_changed, se_finish, se_payload, se_header, se_append, se_present, se_reopen | K dispatches records, commits journal and advances revisions. Host converts foreign values and lends storage |
| Host::replay_copy, CandidateStyle::replay_candidate | se_probe, se_copy | K selects checks and restoration, host owns returned carrier |
| StagedStyle::staged_style | se_style, se_spawn, se_walk, se_remint | K sequences candidate, cleanup, callback and live replay. Host executes each request |

Run ./check.sh with RUST_TREE pointing at the pin and the compiler and cache
environment set. ./check.sh bench compares admission of delivered replies on
identical verdict and checkpoint sequences, including the boundary call.

## Build and evidence

Use LASER and LASER_LEAN_CHECK, private CARGO_TARGET_DIR and LASER_CACHE_DIR
paths, K_PIN or LASER_PIN and EXACT3_PIN or RUST_PIN. The runner
joins sources in order. It builds and verifies the native library before
copying any Rust into scratch. Test generation takes the pin's two modules
through an observer in scratch. For integration the runner restores the
tests byte for byte and installs the adapter in place of src/lib.rs.
The consumer is exact-session-host-conformance. Its notes and replayed
fixtures exercise the host through the public traits.

Each session lends K a five-word state buffer for count, first secure
event, applied revision, presented revision and candidate sequence.
The storage header tracks row count, byte length and payload slot count.
Each six-word row holds a tag, a verdict, a scalar or payload index and
three text spans. K computes required growth and refuses short buffers
before copying. On success se_append returns zero for local data or a
one-based payload slot. All ones signals refusal. Clearing releases
the whole prefix, including every reply slot. The adapter supplies the
backing allocations for generated reply rows and raw bytes. Scroll uses
the test ID and a one-byte motion tag in two text spans. The scalar
stores raw bits for By or Offset. Only an old untyped tag 7 with no
motion span still requests a foreign slot. The installed probe checks
all four variants, signed zero, a NaN payload and zero slot transfers.
Journal and capture growth check the ABI width and reserve backing
storage before publication. The reference uses native-width Vec lengths.
The K array ABI has a 32-bit limit. Allocation failure outside these
paths remains unverified.

The adapter remains substantial. It owns filesystem and socket operations,
the session client, the scene, callback invocation, backing storage for
launch snapshots, paths and construction of typed requests and responses. See research.md
for remaining policy. No shipping Rust has been removed.

Scaffolding includes 62 Rust oracle and trace lines, 227 generated-input
lines, 189 probe lines, 32 benchmark lines, 529 Python runner, base check, observation
and trace lines, 38 replay lines, 11 Wasm driver lines, 1,342 adapter
lines including the installer and 484 private K test lines.
The optional combined runner adds 100 Python lines.

The immutable launch capture stores contract bytes in the first entry,
then path and content spans for each design. K decides which existing
designs to restore when building a candidate and when to transfer the
first token preimage. The adapter exposes paths through Unix OsStr bytes.

The replay cursor packs the journal index and next operation into a u64.
After each act, K compares the returned verdict before requesting
presentation. A failed operation stops the walk. For reminting, se_remint scans the released
SesCapability rows using se_find and se_live. The host converts the
selected foreign value. se_changed compares the checkpoints from the
client. The adapter supplies the loan, then the K append publishes a
reply slot only after the bytes and all header pairs have been copied.
replies.lsrk imports the immutable session lead types directly from
vendor/session/types.lsrk. Duplicate fields and their order survive.
Binary payloads are distinct from UTF-8 messages.

Run ./check.sh pair to install both this adapter and the sibling session
API into one scratch workspace. The runner gives each static library a
distinct symbol prefix because they share vendored routines. It reruns
the three Cargo suites and records the counts and K source digests in
$CARGO_TARGET_DIR/session-pair/paired.json. The committed snapshot is
oracle/paired.json. The paired installer restores the reference sources
and removes temporary build scripts on exit, including on failure.

## File effects and tests

The engine borrows one directory entry name at a time as OS bytes.
K compares the last path component, skips .exact directories and
distinguishes a file named .forma from a file with the forma extension.
The host supplies ReadDir handles in a stack. Finishing the outermost
directory ends traversal. The host drops the whole stack on I/O error.

For each revision, K requests the optional manifest, then a sibling
app.forma check if necessary. K selects the design before requesting
app.contract, hashes the contents and writes either 16 hex digits or a
read diagnostic. Reopen resets both revision counters after the client
succeeds. K stores clock presence independently from the raw 64-bit value.

Use Rust 1.100.1. The check regenerates the observed Rust tests, compares
them to oracle/vectors.lsrk and adds private tests before replay.

## Mutation checks

The full check verifies the recorded sweeps against the compiler pin,
ordered K sources, every vendor file, tests, vectors and runner inputs.
The baseline suite runs afresh on all three arms and Wasm. Each directed
fault must fail a test. A focused driver stops at the first false
result in a test that can reach the edited file. An inconclusive run
requires a complete three-arm report with a failing test. The recorded
test names, stages and changes are in oracle/directed.json.

Run `SESSION_MUTATION_JOBS=2 python3 -B oracle/sweeps.py` to recreate
the directed report under CARGO_TARGET_DIR. To sample an edited file
from this directory, use the following command and save its TSV in
scratch. The fast command reads only the committed oracle and K.

```sh
kmutate storage.lsrk --root . --seed 971 --max 6 --jobs 2 --timeout 3600 \
  --fast 'python3 -B oracle/replay.py --fast storage.lsrk' \
  --run 'python3 -B oracle/replay.py' --out "$CARGO_TARGET_DIR/storage.tsv"
```

After reviewing any survivors, install the directed JSON as
oracle/directed.json and pass the sample TSV files to
`python3 -B oracle/review.py` to write the sample table and manifest.
Use a fresh compiler and source comparison when the inputs change.

The oracle includes 570 Rust lines for probes, benchmarks, generation
and comparison, 959 Python lines for preparation, verification and
replay, 11 Wasm driver lines and 495 private K test lines.
The adapter and its installer add 1,342 lines.

## Clean checkout

Use the environment above and Rust 1.100.1. Run ./check.sh build with
RUST_TREE unset to verify and build K alone. For the full ./check.sh and
./check.sh bench set RUST_TREE to the pinned export. All build outputs
go under $CARGO_TARGET_DIR/exact-session-host-engine, including build.json,
evidence.json and bench.csv. The committed files are snapshots copied
after successful runs. The runner never updates files in the checkout.

The full check also builds oracle/generated.rs with the unmodified API
package and links the release K archive. It runs one million seeded
iterations. For integration, oracle/observe.py instruments a scratch copy
of the generated Rust bindings. It records a hit only after a successful
native call, checks oracle/required.txt and repeats an exercising command
with each binding separately returning early. The test or its output
comparison must fail. The runner refuses a compile failure in place of
a skipped call. The extra probe runs against both installations and
compares their output byte for byte. The runner also changes each
successful native return in isolation. It requires a different public
result, failed check or change in actual downstream host calls.
Another 18 controls change the data written by all 16 mutable bindings,
a capture span and the source restoration action. Each control must
reach the selected binding and produce the predicted bytes or a specific
typed comparison failure. See research.md for the coverage limits.

The build checks base against the newest published snapshot, currently
007. It checks every other vendored file against its source in this
checkout, including those outside the join. The inventory in
oracle/peers.txt detects additions and removals. See AUDIT-RESPONSE.md
for the audit regressions and mutation samples.
