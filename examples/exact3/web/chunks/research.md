# Static web chunk study

## Ratchets

The primary baseline is ratchets256, 50,000 calls over the same 256 logical
spans in preallocated storage. Alternate order for nine pairs and compare
checksums. Report elapsed ns and live input bytes. Both loops allocate
nothing per call. This excludes Rust-to-column conversion and measures
the K binding. The shared machine and differing layouts preclude a parity
claim. Rust uses u128. K divides the bounded scaled total upwards before
comparison to keep the threshold exact for all u64 denominators.

## Headers and integrity

Base snapshot 006 supplies constant-space SHA-256, canonical base64 decoding,
encoding and UTF-8. K maps the two URL digits and removes padding. Keeping
the validator tied to a decoded length of 32 rejects alternate spellings.
The K origin set is a scan of preceding rows, quadratic for many grants.
Reference tests drive the recording entry points in oracle/vectors.rs.
All three builds compare bytes and refusals, including a one-byte-short
destination before each successful write. The browser does no work here.

## Documents

K holds a temporary lowercase copy per HTML slice and a span arena per
document. Map contents are opaque. The two surrounding slices validate
independently. Publication checks each document in supplied order, then
sorts the output index by filename and replaces prior entries of the same
name. The adapter converts that table to the existing Rust Value type.
No JSON parser or serializer runs in the adapter.

Five early refusal replays ran out of output space writing the first valid
document before they could reach a malformed second one. The replay now
reserves that space and compares the second diagnostic. Native generation
composes tags, quotes, Unicode whitespace, raw text, map ranges, broken UTF-8,
controls, digests and origins. The first million iterations agreed for each
of seven policy paths. Each input is checked at run time, with exact errors.

## Closures

No shared ECMAScript parser and scope graph were available. The local
chunk_js fragment uses a token arena with delimiter links, lexical binding
ranges and byte offsets. The first regular function supplies the session.
The close pass stores reference points once per template, unions writes,
then emits modules in key order. Getter fields compare as rendered text.
The seed from the Rust test invokes three extra analyses with empty bindings.
K checks the resulting six calls separately from the ordinary three.

The fragment covers ASCII identifiers, quoted literals, comments, simple
declarations, parameters, assignments, updates, property and shorthand
references. It lacks general ECMAScript syntax checking, full scope rules,
regular expression literals, interpolation, escaped names, general patterns
and Oxc diagnostics. Some unsupported inputs return -12, others can produce
a different result. It cannot safely replace Oxc for arbitrary modules.
The million generated cases vary names, reads, writes and template bodies in
this fragment. They cannot establish parser equivalence. The Rust suite
keeps chunk_closure.rs unchanged. No closure integration credit is claimed.
