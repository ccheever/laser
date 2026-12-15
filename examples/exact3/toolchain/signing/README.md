# Checkpoints in trust_publish.rs

Run `./signing/check.sh` from the crate with the environment described
in the [crate README](../README.md). The default run rebuilds a release
library, checks the saved transcript against pinned Rust, replays it
under laser test and Wasm and requires every seeded change to fail
an assertion. `./signing/check.sh harvest` regenerates the transcript.
The crate's full gate also replaces the four corresponding Rust function
bodies in its scratch Unix overlay. The original tests stay unchanged.

## Checkpoint loans

The entry points below have the prefix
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

## Root and signature checks

`verify_origin` takes the envelope, root domain and channel, exact
root digest, packed targets keys, version, automated-policy flag and
threshold. Keep the same private outputs as for parsing. K parses the
active header, checks domain, channel, root version and digest, and
requires a timestamp digest exactly for automated roots. Only then
does it check the targets signatures on the original payload. Publish
the checkpoint only on zero. The remaining codes use the same error
writer as the parser.

`threshold` takes a packed role, ordered signature rows, payload
and threshold. A role entry is a little-endian u32 byte length, the
label and 32 public key bytes. A signature row contains a 64-byte
canonical hex label and a 64-byte signature. Only parsed envelopes
feed this function. There are at most sixteen rows. The trust port
deduplicates pairs, queues candidates under the first matching key
and checks one per key each round. Its empty verifier transcript
selects K Ed25519. This is the trust port's experimental, variable-time
verifier for public inputs.

The isolated reference copies the pinned private functions into a
scratch module and uses the public Rust parser. The fixed comparisons
include the signed Unix fixture, both freshness policies, earlier
parse errors, duplicate and unknown IDs, repeated keys and a full
sixteen-signature list. A million more role comparisons vary the
input IDs, with one thousand each for a valid signature, a changed
signature and an unmet threshold. The rest exercise absent IDs.
The three-arm test grants Pilot 50 million steps per case for the
multi-signature cases. The private test also exercises the UTF-8
and SHA-256 interfaces used by the assembled trust module.

Rust still issues signatures, checks metadata freshness and rollback,
and manages confined directories and publication. See [coverage](coverage.csv).
