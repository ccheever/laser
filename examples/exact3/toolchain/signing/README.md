# Checkpoints in trust_publish.rs

Run `./signing/check.sh` from the crate with the environment described
in the [crate README](../README.md). The default run rebuilds a release
library, checks the saved transcript against pinned Rust, replays it
under laser test and Wasm and requires every seeded change to fail
an assertion. `./signing/check.sh harvest` regenerates the transcript.
The crate's full gate also replaces the two corresponding Rust function
bodies in its scratch Unix overlay. The original tests stay unchanged.

## Checkpoint loans

The three entry points in checkpoint.lsrk have the prefix
`xtc_trust_publish_`. All positions and lengths count bytes.

* `parse_checkpoint` borrows bytes and the expected header. Supply
  27 private u64 words and 1,120 private output bytes. On success
  (zero), word 0 is the signed payload length. Pairs 1–2 and 3–4
  are offsets and lengths for the domain and channel. Words 5–8
  hold root version, targets sequence, timestamp sequence floor
  and time floor. Word 9 indicates a timestamp digest. Word 10
  counts signatures. Words starting at 11 point to each 64-byte
  lowercase ID in input order. The decoded buffer holds three
  32-byte digests and up to sixteen 64-byte signatures. Ignore the
  third digest if absent. Keep the input alive until all views are
  released. Discard both outputs on failure.
* `checkpoint_error` renders a refusal tag. The adapter attaches
  the fixed trust refusal code and no remedy. Tag 255 reports a
  short output loan to the adapter.
* `format_checkpoint` takes the header, domain, channel, the first
  ten words and the three digest slots. It writes the unsigned
  payload and returns the required length. Discard a short output
  and retry. Zero indicates a malformed loan.

The tests compare the borrowed payload address, bytes, structured
fields, signature order and complete errors. Fixed fixtures include
an envelope made with the pinned Unix signer and synthetic seeds,
using the setup in tests/confined_and_http.rs. The generated check
compares one million formatted payloads and one million parses of
their envelopes and corruptions. The Wasm test stack is 128 KiB
for the byte cap fixtures. The production parser borrows its input.

This slice has no authority to trust or publish a checkpoint.
Signature thresholds, freshness, signing and durable transitions
remain with Rust. See [coverage](coverage.csv).
