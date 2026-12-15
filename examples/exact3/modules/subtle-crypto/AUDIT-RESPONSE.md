# Independent audit response

## C1 — compact SEC1 keys

The exact tag 05 point, message and signature from the report failed on the previous K implementation. The new test also checks a tampered message. The decoder now selects the smaller of y and p−y for compact keys, after converting from Montgomery form. Tags 02 and 03 select parity. Tag 04 supplies both coordinates. All forms retain field and curve checks.

The full check runs `oracle/sec1.rs` against Rust and then the native adapter. Four signing keys × 256 tags × lengths 0 through 67 × two messages give 139,264 comparisons. The transcript lists every accepted tuple and the count per signing key. Any accepted tampered message fails the run. The committed K suite includes a compact success, malformed coordinates, invalid tags, both compressed parities and short and long signatures. The length guard rejects lengths other than 33 and 65 before decoding.

## C2 — padding, counter and decimal mutations

The Rust oracle covers SHA-384 and SHA-512 HMAC messages of 112, 113 and 240 bytes, AES-GCM across the counter carry, and formatting a 20-digit public error field. The fixed mutation list changes the padding expression for each digest, shortens the counter and decimal loops and reverses compact point selection. Each must produce a failed K test.

## C3 — large outputs

A single portable K slice cannot hold 2^32 bytes. The adapter now lends successive aligned windows for large GCM and PBKDF2 results. K carries the GHASH accumulator, authenticated byte count, CTR position and PBKDF2 block index. The host keeps the whole output private until success. An invalid final tag discards all earlier plaintext.

The split-loan Rust comparison covers seal and open. The native supplemental test tampers with an earlier chunk and compares a multi-window derivation with one continuous derivation. Private counter tests use independent AES block answers from OpenSSL and Rust HMAC answers at offsets immediately before and at 2^32 and at the last legal block. Refusals cover misalignment, empty intermediate chunks and exhausted counters. No multi-gigabyte allocation was attempted. Other individual input slices, including AAD and passwords, must fit u32. This experimental code remains variable-time and unsuitable for production secrets.
