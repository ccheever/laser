# Session effects

Use the [public interface](../README.md) for all Rust and K names.
The session lends each operation its own mutable state and backing
storage. A return ends every loan. The session frees the stores after
retiring live operations. The effect boundary has four owners.

* Clipboard writes own a mount, FIFO bytes, serial and a single writer.
  Remount drops pending and active writes while preserving the serial.
* HTTP owns the exchange index, dispatch status, aborts, frame lengths,
  UTF-8 validation and ordered headers. The loader supplies resolved
  request rows. The host performs network operations. K stores pending
  descriptors, request bodies and cancellations. A completion before
  publication keeps the pending bytes until take. An abort before
  publication removes them without sending a second notification.
* Local calls own serials, live sequences, continuations and the
  pending byte queue. The engine lends opaque capability identities
  and reports admission and delivery outcomes. K sizes the frame and
  output stores, assigns slots to live loans, prunes revoked scripts
  and requests publication only after successful value decoding.
* Deadlines own a pauseable clock and one outstanding arm. The engine
  supplies its current deadline and verdicts. The host samples time.

These are the ownership targets. See coverage.csv for measured progress.

## Checking the group

Run `./effects/check.sh` from the crate. It regenerates the capture in
a scratch package at the Exact3 pin. It compares all 396 records in
order before building three-arm and wasm32 replays. The capture adds
observers around the original calls. It records the actual engine
completion sequence on a wake, including the sample used by Rust.
For HTTP and local calls it records the pre-call queue plus the
observed publication, removal or refusal. The installed adapter is a
separate build. It replaces these four modules in a fresh copy. A
failed assertion with one K call disabled is required for each entry.
The extra probes cover pausing, a stale wake followed by a due wake
without another query, failure classification and script serials.
The source cases read the same Kotlin, JNI and build files as the Rust
tests, including HTTP registration order and deadline lifecycle calls.
K holds the outstanding deadline and converts elapsed time. The host
retains the opaque construction stamp for the eventual engine call.

`./effects/check.sh audit` also repeats each mechanical sample.
`./effects/check.sh stress` runs the seeded native comparison alone.
`./effects/check.sh bench` runs optimized paired batches of 100,000
three-header decodes. The first pair warms the code. Later rows give
the pair number and Rust and K elapsed nanoseconds. Both paths return
owned strings. The adapter lends 4,096 span bytes and 128 error bytes
per decode. See [the crate research](../research.md) for limitations.

The five release files contain 609 K lines. Scaffolding uses 605 Rust
lines for harvest, marshaling, extra probes, comparison and timing,
764 Rust lines for the adapter, 463 K replay lines, 223 Python lines
and 10 shell lines. The parent accounts for shared utilities.

The archived TSV files retain the earlier samples. The separate
`oracle/current/` directory holds the Update 7 results. The check
verifies the input fingerprint and each output hash, then requires
one reason per surviving edit. To repeat a current sample after
changing an input, work in a scratch copy of the crate and use
the following command for each release file, replacing clipboard
with the module name.

```sh
kmutate effects/clipboard.lsrk --root . --jobs 2 --max 40 \
  --run 'ulimit -t 25 && CARGO_TARGET_DIR="$KMUTATE_ROOT/target" ./effects/check.sh mutant' \
  --out "$CARGO_TARGET_DIR/clipboard.tsv"
```

All 396 observed inputs run on the three builds and Wasm. In the
fresh 200-edit sweep, 198 edits were refused. At the deadline clamp
the two assignments agree on equality. In decimal output the
hexadecimal upper-case flag is unused. The rerun caught every other
edit including six that passed before adding boundary cases.
