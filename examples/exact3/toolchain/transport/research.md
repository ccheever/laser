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
